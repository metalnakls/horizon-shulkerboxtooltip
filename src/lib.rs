//! ShulkerBoxTooltip for Horizon: shows a preview of a container's contents
//! when hovering the container item in an inventory.
//!
//! Ported 1:1 where possible from MisterPeModder/ShulkerBoxTooltip (MIT,
//! Yanis Guaye) @68e7f8e. The full logic core is here: the configuration
//! model with upstream defaults, the color registry with the dyed
//! shulker-box/bundle keys, the compact-preview merge algorithm
//! (ItemStackMergingStrategy + CompactPreviewOrder), the preview providers
//! (generic container, shulker box, bundle, ender chest via the client cache)
//! and the ender chest cache. The client attaches preview images to the
//! seventeen vanilla shulker boxes using Horizon's item part API.

mod ender;
mod grid;
mod preview;
pub mod color;
pub mod config;
pub mod ender_cache;
pub mod item;
pub mod provider;
#[cfg(test)]
mod tests;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Mod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        preview::register(r);
        ender::register(r);
    }

    fn client_disconnecting(
        &self,
        _: &dyn mod_api::ClientHost,
        _: &mut mod_api::ClientDisconnectingEvent,
    ) {
        ender::clear();
    }

    fn render_tooltip_gather_components(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::RenderTooltipGatherComponentsEvent<'_>,
    ) -> mod_api::Flow {
        use mod_api::{TooltipElement::Image, TooltipImageSource};
        if host.setting_bool("bundles").unwrap_or(false)
            && preview::bundle(host, event.stack)
            && event.elements.iter().any(|e| matches!(e, Image(i)
                if matches!(&i.source, TooltipImageSource::ItemPart(s) if s == event.stack)))
        {
            event.elements.retain(|e| !matches!(e, Image(i)
                if matches!(&i.source, TooltipImageSource::Bundle(s) if s == event.stack)));
        }
        mod_api::Flow::Continue
    }
}
