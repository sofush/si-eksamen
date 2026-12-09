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

use super::MessageBroker;

pub async fn try_connect() -> color_eyre::Result<MessageBroker> {
    let environment = connect_environment().await?;
    let stream = stream();
    let producer = environment.producer().build(&stream).await?;
    tracing::info!(stream, "connected to RabbitMQ stream");
    Ok(MessageBroker::RabbitMQ { producer })
}

#[allow(dead_code)]
pub async fn try_consume(consumer_name: &str) -> color_eyre::Result<Consumer> {
    let environment = connect_environment().await?;
    let consumer = environment
        .consumer()
        .name(consumer_name)
        .offset(OffsetSpecification::Next)
        .build(&stream())
        .await?;
    Ok(consumer)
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
