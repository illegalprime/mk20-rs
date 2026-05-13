pub(crate) mod cmd;
pub(crate) mod codec;
pub(crate) mod event;
pub(crate) mod qt;

pub(crate) trait Encode {
    fn encode(&self) -> Vec<u8>;
}
