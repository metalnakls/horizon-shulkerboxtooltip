# Inventory preview

The mod entry registers the shulker, bundle and ender chest item parts in `src/preview.rs`. Horizon
reads the physical left Shift and Alt keys on all platforms. The part decodes
the container component through the game's item registry. Its measurement
and drawing callbacks use the slot layout in `src/grid.rs`. Horizon positions the
image and draws each stack with its own item model.

With the pinned SDK linked in `.horizon/sdk`, run `cargo test --lib` here.
For a client check, place two matching stacks and one named stack in a dyed
box. Hover with left Shift and then add left Alt. Check the merged count,
the separate named stack and the original empty slots in full mode.

The `draw_slot_tooltip` mixin redraws a locked item's current slot while left
Control is held. It leaves inventory input alone. Bundle previews opt into
replacing the vanilla image in the gather hook. The optional play channel
in `src/ender.rs` accepts empty requests from the connection's player and
returns that player's own contents. The client cache expires after three
seconds and clears when the connection ends.

Check that enabling bundle previews yields one image. With the mod on both
peers, compare a changed ender chest to its preview. Disconnect and verify
that preview data does not follow the player to a different server.
