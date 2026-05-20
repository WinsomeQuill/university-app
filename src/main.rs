use db::init_db_from_file;
use dotenvy::dotenv;
use gui::{DecanatApp, Message};
use iced::Task;
use std::env;

fn main() -> iced::Result {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let runtime = tokio::runtime::Runtime::new().expect("Failed to create runtime");
    let pool = runtime.block_on(async {
        if let Err(err) = init_db_from_file(&database_url, "schema.sql").await {
            eprintln!("Warning: DB init error: {}", err);
        }
        db::create_pool(&database_url)
            .await
            .expect("Failed to create pool")
    });

    let pool_clone = pool.clone();
    iced::application(
        move || {
            let app = DecanatApp::new(pool_clone.clone());
            (app, Task::none())
        },
        update,
        view,
    )
    .theme(iced::Theme::Dark)
    .title("ИС Университет 1.0")
    .centered()
    .run()
}

fn update(state: &mut DecanatApp, message: Message) -> Task<Message> {
    state.update(message)
}

fn view(state: &DecanatApp) -> iced::Element<'_, Message> {
    state.view()
}

mod db;
mod gui;
mod utils;
