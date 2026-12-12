//! The server answers only for the authenticated sender. Neither the request
//! nor the response carries a selectable player ID.
use mod_api::{
    ClientHost, IPayloadContext, IPayloadHandler, PayloadBytes, PayloadDirection,
    PayloadHandleError, PayloadId, PlayerRef, Registrar, Tag,
};
use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn channel() -> PayloadId {
    PayloadId("shulkerboxtooltip_sparticle:ender_chest".into())
}

pub(super) fn register(r: &mut dyn Registrar) {
    r.payload_handlers()
        .registrar(env!("CARGO_PKG_VERSION"))
        .optional()
        .play_bidirectional(channel(), Arc::new(SyncChest), Some(Arc::new(SyncChest)));
}

#[derive(Default)]
struct Cache {
    owner: Option<PlayerRef>,
    requested: Option<Instant>,
    received: Option<Instant>,
    entries: Vec<Tag>,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

pub(super) fn clear() {
    CACHE.with(|cache| *cache.borrow_mut() = Cache::default());
}

pub(super) fn entries(host: &dyn ClientHost) -> Option<Vec<Tag>> {
    let owner = host.local_player()?;
    CACHE.with(|cache| {
        let mut c = cache.borrow_mut();
        if c.owner != Some(owner) {
            *c = Cache { owner: Some(owner), ..Cache::default() };
        }
        // Throttle the measurement and draw callbacks together. Unmodded
        // peers reject the optional channel locally without sending bytes.
        if c.requested.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
            c.requested = Some(Instant::now());
            let _ = host.queue_payload_to_server(&channel(), PayloadBytes(Vec::new()));
        }
        (c.received?.elapsed() < Duration::from_secs(3) && !c.entries.is_empty())
            .then(|| c.entries.clone())
    })
}

fn decode(bytes: &[u8]) -> Option<Vec<Tag>> {
    let (Tag::List(entries), used) = Tag::from_network_bytes(bytes, None).ok()? else {
        return None;
    };
    (used == bytes.len() && entries.len() <= crate::grid::SLOTS).then_some(entries)
}

struct SyncChest;

impl IPayloadHandler for SyncChest {
    fn handle(
        &self,
        bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let Ok(player) = context.player() else { return Ok(()) };
        match context.flow() {
            PayloadDirection::ToServer if bytes.0.is_empty() => {
                let Ok(host) = context.server_host() else { return Ok(()) };
                let Some(items) = player.ender_chest(host) else { return Ok(()) };
                let entries = items.into_iter().filter_map(|(slot, item)| {
                    Some(Tag::compound([
                        ("slot", Tag::Int(slot as i32)),
                        ("item", Tag::Compound(item.to_nbt(host)?)),
                    ]))
                }).collect();
                if let Ok(data) = Tag::List(entries).to_network_bytes() {
                    let _ = context.reply(&channel(), PayloadBytes(data));
                }
            }
            PayloadDirection::ToClient => {
                if let Some(entries) = decode(&bytes.0) {
                    CACHE.with(|cache| {
                        let mut c = cache.borrow_mut();
                        if c.owner == Some(player) {
                            c.entries = entries;
                            c.received = Some(Instant::now());
                        }
                    });
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_must_be_one_bounded_list() {
        let entry = Tag::compound([("slot", Tag::Int(26))]);
        let mut reply = Tag::List(vec![entry.clone()]).to_network_bytes().unwrap();
        assert_eq!(decode(&reply), Some(vec![entry.clone()]));
        reply.push(0);
        assert!(decode(&reply).is_none());
        let oversized = Tag::List(vec![entry; 28]).to_network_bytes().unwrap();
        assert!(decode(&oversized).is_none());
    }
}
