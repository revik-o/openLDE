use bon::Builder;
use wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub(crate) struct ViewporterBinding {
    viewporter: WpViewporter,
    destroyed_on_drop: bool,
}

impl ViewporterBinding {
    pub(crate) fn viewporter(&self) -> &WpViewporter {
        &self.viewporter
    }
}

impl Drop for ViewporterBinding {
    fn drop(&mut self) {
        if self.destroyed_on_drop {
            self.viewporter.destroy();
        }
    }
}
