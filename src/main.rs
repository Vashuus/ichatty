#[tokio::main]
async fn main() -> anyhow::Result<()> {
    ichatty::app::run().await
}
