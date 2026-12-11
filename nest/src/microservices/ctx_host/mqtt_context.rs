//! Source: nestjs-upstream/packages/microservices/ctx-host/mqtt.context.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MqttContext<Packet> {
    args: (String, Packet),
}

impl<Packet> MqttContext<Packet> {
    pub fn new(topic: impl Into<String>, packet: Packet) -> Self {
        Self {
            args: (topic.into(), packet),
        }
    }

    pub fn get_topic(&self) -> &str {
        &self.args.0
    }

    pub fn get_packet(&self) -> &Packet {
        &self.args.1
    }

    pub fn get_args(&self) -> &(String, Packet) {
        &self.args
    }
}
