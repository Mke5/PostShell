use std::{collections, io, time::Duration};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::app::App;

mod app;
// mod events;
mod http_client;
mod models;
mod storage;
mod ui;

fn main() {
    if let Err(e) = run_app() {
        eprintln!("RustMan encountered an error: {}", e);
        std::process::exit(1);
    }
    println!("Hello, world!");
}

fn run_app() -> anyhow::Result<()> {
    enable_raw_mode()?;

    let mut stdout = io::stdout();

    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new()?;

    if app.data.collections.is_empty() {
        setup_sample_data(&mut app);
    }

    loop {
        terminal.draw(|frame| {
            ui::draw(frame, &mut app);
        })?;

        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL)
                    {
                        break;
                    }
                    // events::handle_key(&mut app, key)?;
                }
                Event::Resize(_, _) => {}
                _ => {}
            }
        }

        app.tick();

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;

    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    println!("Thanks for using ApiClient CLI! Your data is saved automatically.");
    println!("Run 'apiclient_cli' again to continue where you left off.");

    Ok(())
}

fn setup_sample_data(app: &mut App) {
    app.create_collection("Sample Requests");

    if let Some(collection) = app.data.collections.first_mut() {
        let mut get_posts = models::HttpRequest::new("Get Posts");
        get_posts.url = "https://jsonplaceholder.typicode.com/posts?_limit=5".to_string();
        get_posts.method = models::HttpMethod::GET;
        get_posts.description =
            "Gets a list of sample posts from JSONPlaceholder (a free fake REST API for testing)"
                .to_string();
        collection.requests.push(get_posts);

        let mut create_post = models::HttpRequest::new("Create Post");
        create_post.url = "https://jsonplaceholder.typicode.com/posts".to_string();
        create_post.method = models::HttpMethod::POST;
        create_post.body_type = models::BodyType::Json;
        create_post.body = "{\n  \"title\": \"My New Post\",\n  \"body\": \"This is the content\",\n  \"userId\": 1\n}".to_string();
        create_post
            .headers
            .push(models::KeyValue::new("Content-Type", "application/json"));
        create_post.description = "Creates a new post using a JSON body".to_string();
        collection.requests.push(create_post);

        let mut get_user = models::HttpRequest::new("Get User");
        get_user.url = "https://jsonplaceholder.typicode.com/users/1".to_string();
        get_user.method = models::HttpMethod::GET;
        get_user.description = "Gets user #1 from the test API".to_string();
        collection.requests.push(get_user);

        let mut ip_info = models::HttpRequest::new("IP Address Info");
        ip_info.url = "https://httpbin.org/ip".to_string();
        ip_info.method = models::HttpMethod::GET;
        ip_info.description =
            "Returns your IP address - great for testing connectivity".to_string();
        collection.requests.push(ip_info);
    }

    let mut sample_env = models::Environment::new("Development");
    sample_env.variables.insert(
        "BASE_URL".to_string(),
        "https://jsonplaceholder.typicode.com".to_string(),
    );
    sample_env
        .variables
        .insert("API_KEY".to_string(), "your-api-key-here".to_string());
    sample_env
        .variables
        .insert("USER_ID".to_string(), "1".to_string());
    app.data.environments.push(sample_env);

    let _ = app.save();
}
