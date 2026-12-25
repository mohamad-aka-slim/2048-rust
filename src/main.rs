use game_2048::app::App;
use game_2048::storage::Persistence;

fn main() -> anyhow::Result<()> {
    App::new(Persistence::default())?.run()
}
