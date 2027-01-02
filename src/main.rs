plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("kavita", plugin_toolkit::plugin_version!())
        .service(kavita::KavitaBackend::new("kavita"))
        .serve()
}
