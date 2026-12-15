use color_eyre::eyre::WrapErr;
use futures::StreamExt;
use rabbitmq_stream_client::{
    Consumer,
    Environment,
    error::StreamCreateError,
    types::{
        ByteCapacity,
        OffsetSpecification,
        ResponseCode,
    },
};
use sqlx::PgPool;

use super::{
    MessageBroker,
    OrderEvent,
};
use crate::reservation;

pub async fn try_connect() -> color_eyre::Result<MessageBroker> {
    let environment = connect_environment().await?;
    let stream = stream();
    let producer = environment.producer().build(&stream).await?;
    tracing::info!(stream, "connected to RabbitMQ stream");
    Ok(MessageBroker::RabbitMQ { producer })
}

pub async fn consume(pool: PgPool) -> color_eyre::Result<()> {
    let mut consumer = try_consume("order-reservation-consumer").await?;

    while let Some(delivery) = consumer.next().await {
        let delivery = match delivery {
            Ok(delivery) => delivery,
            Err(error) => {
                tracing::warn!(%error, "could not read from RabbitMQ stream");
                continue;
            }
        };

        let Some(data) = delivery.message().data() else {
            tracing::warn!(offset = delivery.offset(), "stream message had no body");
            continue;
        };

        let event: OrderEvent = match serde_json::from_slice(data) {
            Ok(event) => event,
            Err(error) => {
                tracing::warn!(%error, offset = delivery.offset(), "invalid order event");
                continue;
            }
        };

        let OrderEvent::OrderPlaced { order_id } = event;

        match reservation::reserve_order(&pool, order_id).await {
            Ok(true) => tracing::info!(
                order_id,
                offset = delivery.offset(),
                "reserved order from RabbitMQ stream"
            ),
            Ok(false) => tracing::info!(
                order_id,
                offset = delivery.offset(),
                "order already reserved or cancelled"
            ),
            Err(error) => {
                tracing::warn!(order_id, %error, "could not reserve order from stream");
                continue;
            }
        }

        consumer
            .store_offset(delivery.offset())
            .await
            .wrap_err("could not store stream offset")?;
    }

    Ok(())
}

async fn try_consume(consumer_name: &str) -> color_eyre::Result<Consumer> {
    let environment = connect_environment().await?;
    let consumer = environment
        .consumer()
        .name(consumer_name)
        .offset(offset_specification())
        .build(&stream())
        .await?;
    Ok(consumer)
}

fn offset_specification() -> OffsetSpecification {
    match std::env::var("RABBITMQ_OFFSET").as_deref() {
        Ok("first") | Ok("First") => OffsetSpecification::First,
        _ => OffsetSpecification::Next,
    }
}

fn stream() -> String {
    std::env::var("RABBITMQ_STREAM")
        .unwrap_or_else(|_| String::from("rabbitmq-order-stream"))
}

async fn connect_environment() -> color_eyre::Result<Environment> {
    let hostname = std::env::var("RABBITMQ_HOSTNAME")
        .unwrap_or_else(|_| String::from("rabbitmq"));
    let password = std::env::var("RABBITMQ_PASSWORD")
        .unwrap_or_else(|_| String::from("rabbitmq"));
    let username = std::env::var("RABBITMQ_USERNAME")
        .unwrap_or_else(|_| String::from("rabbitmq"));
    let port = std::env::var("RABBITMQ_PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(5552);

    let environment = Environment::builder()
        .host(&hostname)
        .port(port)
        .password(&password)
        .username(&username)
        .load_balancer_mode(true)
        .build()
        .await?;

    let create_response = environment
        .stream_creator()
        .max_length(ByteCapacity::MB(50))
        .create(&stream())
        .await;

    match create_response {
        Ok(()) => {}
        Err(StreamCreateError::Create { stream, status }) => {
            if status != ResponseCode::StreamAlreadyExists {
                tracing::warn!(
                    stream,
                    ?status,
                    "could not create RabbitMQ stream"
                );
            }
        }
        Err(StreamCreateError::Client(error)) => {
            tracing::warn!(%error, "could not create RabbitMQ stream");
        }
    }

    Ok(environment)
}
