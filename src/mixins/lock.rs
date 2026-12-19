// The public tooltip event runs only when a stack is under the pointer.
// Keep drawing the locked slot when the pointer leaves the inventory grid.
fn lock(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
) -> core::ops::ControlFlow<()> {
    use core::ops::ControlFlow;
    use std::cell::Cell;
    thread_local! {
        static LOCKED: Cell<Option<(crate::game::Screen, usize, (f32, f32))>> = const { Cell::new(None) };
    }
    let previous = LOCKED.take();
    if game.carried.is_some() || !game.is_key_down("key.keyboard.left.control") {
        return ControlFlow::Continue(());
    }
    let position = previous
        .filter(|(screen, _, _)| *screen == game.screen)
        .or_else(|| {
            let cursor = game.cursor.pixel();
            game.slot_at(batch, cursor.0, cursor.1)
                .map(|slot| (game.screen, slot, cursor))
        });
    let Some((_, slot, (x, y))) = position else { return ControlFlow::Continue(()) };
    let Some(stack) = game.slot_view(slot) else { return ControlFlow::Continue(()) };
    let id = stack.item.as_ref();
    if !matches!(id, "minecraft:shulker_box" | "minecraft:bundle" | "minecraft:ender_chest")
        && !id.ends_with("_shulker_box") && !id.ends_with("_bundle")
    {
        return ControlFlow::Continue(());
    }
    let mut size = None;
    game.native_tooltip_component(&stack, &mut size);
    if size.is_none() {
        return ControlFlow::Continue(());
    }
    LOCKED.set(position);
    game.draw_stack_tooltip(batch, &stack, x, y);
    ControlFlow::Break(())
}
