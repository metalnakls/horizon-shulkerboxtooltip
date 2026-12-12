//! Attach the preview to the tooltip's image pass. Horizon measures and
//! positions the entire tooltip, including lines added by other mods.
use crate::color::{ColorKey, DEFAULT_CATEGORY, DYED, SHULKER_BOX_ID};
use crate::config::{DEFAULT_FULL_PREVIEW_KEY, DEFAULT_PREVIEW_KEY};
use mod_api::{
    ClientHost, ComponentId, ItemPart, ItemResource, ItemStack, Registrar, SettingSpec, Tag,
    TooltipComponentDrawEvent, TooltipComponentEvent,
};

use crate::grid::{BORDER, CELL, Cell, SLOTS, WIDTH, layout, mode, size};

#[derive(Clone)]
struct BoxPreview(u32);

pub(super) fn register(r: &mut dyn Registrar) {
    for (key, label) in [
        ("bundles", "shulkerboxtooltip.setting.bundles"),
        ("always_on", "shulkerboxtooltip.setting.always_on"),
        ("swap_modes", "shulkerboxtooltip.setting.swap_modes"),
    ] {
        let _ = r.register_setting(SettingSpec::toggle(key, label, false));
    }
    let plain = r.item_key("minecraft:shulker_box");
    r.item_part(plain, BoxPreview(0x976797));
    let chest = r.item_key("minecraft:ender_chest");
    r.item_part(chest, BoxPreview(0x0b4b41));
    let bundle = r.item_key("minecraft:bundle");
    r.item_part(bundle, BoxPreview(0x844b2b));
    for (name, dye) in DYED {
        let bundle = r.item_key(&format!("minecraft:{name}_bundle"));
        r.item_part(bundle, BoxPreview(ColorKey::of_dye(DEFAULT_CATEGORY, "bundle", dye).rgb() as u32));
        let id = format!("{name}_{SHULKER_BOX_ID}");
        let key = r.item_key(&format!("minecraft:{id}"));
        let rgb = ColorKey::of_dye(DEFAULT_CATEGORY, &id, dye).rgb();
        r.item_part(key, BoxPreview(rgb as u32));
    }
}

fn slot(entry: &Tag, capacity: usize) -> Option<usize> {
    let n = match entry.get("slot")? {
        Tag::Int(n) => *n,
        Tag::Byte(n) => i32::from(*n),
        Tag::Short(n) => i32::from(*n),
        _ => return None,
    };
    (0..capacity as i32).contains(&n).then_some(n as usize)
}

pub(super) fn bundle(host: &dyn ClientHost, stack: &ItemStack) -> bool {
    let id = stack.item().id(host);
    id == "minecraft:bundle" || (id.starts_with("minecraft:") && id.ends_with("_bundle"))
}

fn entries(host: &dyn ClientHost, stack: &ItemStack) -> Option<Vec<Tag>> {
    let display = mod_api::TooltipDisplay::for_stack(stack);
    if bundle(host, stack) {
        if !host.setting_bool("bundles").unwrap_or(false) || !display.shows("minecraft:bundle_contents") {
            return None;
        }
        let Tag::List(items) = ItemResource::of(stack)
            .value(host, &ComponentId::new("minecraft:bundle_contents")?)? else { return None };
        let count = items.len().min(64);
        return (count > 0).then(|| items.into_iter().take(count).enumerate().map(|(i, item)| {
            Tag::compound([("slot", Tag::Int((64 - count + i) as i32)), ("item", item)])
        }).collect());
    }
    if !display.shows("minecraft:container") {
        return None;
    }
    let resource = ItemResource::of(stack);
    if resource.value(host, &ComponentId::new("minecraft:container_loot")?).is_some() {
        return None;
    }
    let Tag::List(entries) = resource.value(host, &ComponentId::new("minecraft:container")?)? else {
        return None;
    };
    (!entries.is_empty()).then_some(entries)
}

fn contents(host: &dyn ClientHost, stack: &ItemStack) -> Option<Vec<Option<Cell<ItemStack>>>> {
    let full = mode(
        host.setting_bool("always_on").unwrap_or(false),
        host.is_key_down(DEFAULT_PREVIEW_KEY),
        host.is_key_down(DEFAULT_FULL_PREVIEW_KEY),
        host.setting_bool("swap_modes").unwrap_or(false),
    )?;
    let entries = if stack.item().id(host) == "minecraft:ender_chest" {
        crate::ender::entries(host)?
    } else {
        entries(host, stack)?
    };
    let capacity = if bundle(host, stack) { 64 } else { SLOTS };
    let mut slots: Vec<_> = (0..capacity).map(|_| None).collect();
    for entry in entries {
        let Some(index) = slot(&entry, capacity) else { continue };
        let Some(Tag::Compound(nbt)) = entry.get("item") else { continue };
        let Some(item) = ItemStack::from_nbt(host, nbt) else { continue };
        slots[index] = Some(Cell { count: u64::from(item.count()), item });
    }
    if slots.iter().all(Option::is_none) {
        return None;
    }
    Some(layout(slots, full, ItemStack::is_stackable_with))
}

#[mod_api::horizon_part]
impl ItemPart for BoxPreview {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        if host.is_key_down(DEFAULT_PREVIEW_KEY)
            || host.setting_bool("always_on").unwrap_or(false)
            || entries(host, event.stack).is_none()
        {
            return;
        }
        let hint = mod_api::Text::translate("shulkerboxtooltip.hint", vec![]);
        event.lines.push((hint, 0xaaaaaaff));
    }

    fn tooltip_component(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentEvent<'_>,
    ) -> Option<[f32; 2]> {
        Some(size(contents(host, event.stack)?.len()))
    }

    fn tooltip_component_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentDrawEvent<'_>,
    ) {
        let Some(cells) = contents(host, event.stack) else { return };
        let [left, top] = event.origin;
        let [w, h] = size(cells.len());
        let draw = &mut *event.draw;
        draw.fill([left, top, w, h], 0xff000000 | self.0);
        draw.fill([left + 1.0, top + 1.0, w - 2.0, h - 2.0], 0x66000000);
        for (i, cell) in cells.into_iter().enumerate() {
            let x = left + BORDER + (i % WIDTH) as f32 * CELL;
            let y = top + BORDER + (i / WIDTH) as f32 * CELL;
            draw.fill([x, y, CELL, CELL], 0x66ffffff);
            draw.fill([x, y, 17.0, 17.0], 0x99000000);
            draw.fill([x + 1.0, y + 1.0, 16.0, 16.0], 0x66ffffff);
            let Some(cell) = cell else { continue };
            if draw.item_stack(&cell.item, [x + 1.0, y + 1.0], 16.0) && cell.count > 1 {
                let text = if cell.count >= 1000 {
                    let tenths = cell.count / 100;
                    if tenths % 10 == 0 {
                        format!("{}k", tenths / 10)
                    } else {
                        format!("{}.{}k", tenths / 10, tenths % 10)
                    }
                } else {
                    cell.count.to_string()
                };
                let right = (x + CELL - draw.text_width(&text)).max(left);
                draw.text(&text, [right, y + 10.0], u32::MAX, true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_and_bundle_slot_limits_differ() {
        for bad in [-1, 27] {
            assert_eq!(slot(&Tag::compound([("slot", Tag::Int(bad))]), SLOTS), None);
        }
        let entry = Tag::compound([("slot", Tag::Int(63))]);
        assert_eq!(slot(&entry, 64), Some(63));
    }
}
