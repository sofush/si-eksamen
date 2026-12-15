mod event;
mod producer;

use color_eyre::eyre::{
    WrapErr,
    eyre,
};
use rabbitmq_stream_client::{
    NoDedup,
    Producer,
    types::Message,
};

pub use event::OrderEvent;
pub use producer::{
    consume,
    try_connect,
};

pub enum MessageBroker {
    RabbitMQ { producer: Producer<NoDedup> },
}

impl MessageBroker {
    pub async fn publish(&self, event: &OrderEvent) -> color_eyre::Result<()> {
        match self {
            Self::RabbitMQ { producer } => {
                Self::publish_with_rabbitmq(producer, event).await
            }
        }
    }

    async fn publish_with_rabbitmq(
        producer: &Producer<NoDedup>,
        event: &OrderEvent,
    ) -> color_eyre::Result<()> {
        let payload = serde_json::to_vec(event)
            .wrap_err("failed to serialize order event")?;
        let message = Message::builder().body(payload).build();

        let confirmation = producer
            .send_with_confirm(message)
            .await
            .wrap_err("failed to publish order event")?;

        if !confirmation.confirmed() {
            return Err(eyre!(
                "order event {} was not confirmed by RabbitMQ: {:?}",
                event.event_type(),
                confirmation.status()
            ));
        }

        Ok(())
    }
}
