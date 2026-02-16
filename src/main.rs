//! Minimal COSMIC app that shows live ATP scores.
//! Uses the unofficial ATP JSON endpoint (see disclaimer at top of README).

use cosmic::{
    app::{self, Command, Core},
    iced::{
        executor, Alignment, Application, Color, Column, Command as IcedCommand,
        Container, Length, Settings, Subscription, Text,
    },
    theme,
};
use reqwest::Client;
use serde::Deserialize;
use std::time::{Duration, Instant};

/// ---------------------------------------------------------------------------
/// 1️⃣  Data structures for the ATP JSON payload
/// ---------------------------------------------------------------------------
#[derive(Debug, Deserialize, Clone)]
struct AtpMatch {
    #[serde(rename = "eventId")]
    event_id: String,

    #[serde(rename = "playerOneName")]
    player_one_name: String,

    #[serde(rename = "playerTwoName")]
    player_two_name: String,

    #[serde(rename = "currentScore")]
    current_score: Option<String>,

    #[serde(rename = "status")]
    status: String,

    // There are many more fields – we only keep the ones we need.
}

/// The whole response from the ATP endpoint is an array of matches.
type AtpResponse = Vec<AtpMatch>;

/// ---------------------------------------------------------------------------
/// 2️⃣  Application state
/// ---------------------------------------------------------------------------
#[derive(Default)]
struct TennisApp {
    /// Cached matches – empty until the first successful fetch.
    matches: Vec<AtpMatch>,
    /// When we last refreshed (used only for UI display).
    last_update: Option<Instant>,
    /// Simple error flag – if the fetch failed we show a message.
    fetch_error: bool,
}

#[derive(Debug, Clone)]
enum Message {
    /// New data arrived from the HTTP request.
    NewData(Result<AtpResponse, String>),
    /// Tick every N seconds to trigger another fetch.
    Tick,
}

/// ---------------------------------------------------------------------------
/// 3️⃣  Implementation of the `Application` trait (the core of libcosmic)
/// ---------------------------------------------------------------------------
impl Application for TennisApp {
    type Executor = executor::Default;
    type Message = Message;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        // Kick off the first fetch immediately.
        (
            Self::default(),
            IcedCommand::perform(fetch_live_scores(), Message::NewData),
        )
    }

    fn title(&self) -> String {
        "ATP Live Scores (COSMIC)".into()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::NewData(Ok(data)) => {
                self.matches = data;
                self.last_update = Some(Instant::now());
                self.fetch_error = false;
                // Schedule next tick after 30 s
                IcedCommand::perform(async { tokio::time::sleep(Duration::from_secs(30)).await }, |_| Message::Tick)
            }
            Message::NewData(Err(err)) => {
                eprintln!("Fetch error: {}", err);
                self.fetch_error = true;
                // Retry after a longer pause (60 s) if we errored.
                IcedCommand::perform(async { tokio::time::sleep(Duration::from_secs(60)).await }, |_| Message::Tick)
            }
            Message::Tick => {
                // Fire off another fetch.
                IcedCommand::perform(fetch_live_scores(), Message::NewData)
            }
        }
    }

    fn view(&self) -> cosmic::Element<'_, Message> {
        // Header
        let header = Text::new("ATP Live Scores")
            .size(30)
            .color(Color::WHITE)
            .horizontal_alignment(Alignment::Center);

        // Status line (last update or error)
        let status = if self.fetch_error {
            Text::new("⚠️ Could not fetch live data – will retry")
                .size(14)
                .color(Color::from_rgb8(255, 100, 100))
        } else if let Some(t) = self.last_update {
            let secs = t.elapsed().as_secs();
            Text::new(format!("Last refreshed {secs}s ago"))
                .size(14)
                .color(Color::from_rgb8(180, 180, 180))
        } else {
            Text::new("Fetching data…").size(14).color(Color::from_rgb8(180, 180, 180))
        };

        // List of matches
        let mut matches_column = Column::new().spacing(8).padding([10, 0, 10, 0]);

        if self.matches.is_empty() && !self.fetch_error {
            matches_column = matches_column.push(Text::new("No live matches at the moment"));
        } else {
            for m in &self.matches {
                // Build a single line: "Player A vs Player B – Score – Status"
                let line = format!(
                    "{} vs {} — {} — {}",
                    m.player_one_name,
                    m.player_two_name,
                    m.current_score.clone().unwrap_or_else(|| "-".into()),
                    m.status
                );
                matches_column = matches_column.push(Text::new(line));
            }
        }

        // Assemble everything
        let content = Column::new()
            .push(header)
            .push(status)
            .push(matches_column)
            .spacing(12)
            .align_items(Alignment::Center);

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x()
            .center_y()
            .style(theme::Container::Transparent)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        // No background subscription needed – we drive everything from the Tick messages.
        Subscription::none()
    }
}

/// ---------------------------------------------------------------------------
/// 4️⃣  Async fetch helper
/// ---------------------------------------------------------------------------
async fn fetch_live_scores() -> Result<AtpResponse, String> {
    // This is the *unofficial* JSON endpoint the ATP website uses.
    // It may change without notice.
    const URL: &str = "https://www.atptour.com/-/live-scores/api/v1/events?lang=en";

    let client = Client::builder()
        .user_agent("tennis-live-cosmic/0.1 (+https://github.com/yourname/tennis-live-cosmic)")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(URL)
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    // The endpoint returns an array of objects.
    let data = resp
        .json::<AtpResponse>()
        .await
        .map_err(|e| format!("JSON parse error: {}", e))?;

    Ok(data)
}

/// ---------------------------------------------------------------------------
/// 5️⃣  Main entry point – starts the COSMIC runtime
/// ---------------------------------------------------------------------------
fn main() -> iced::Result {
    // Enable the default COSMIC theme (dark) – you can change to Light if you wish.
    let settings = Settings {
        // The `window` field can be tweaked for size, position, etc.
        window: cosmic::iced::window::Settings {
            size: (600, 400),
            ..Default::default()
        },
        ..Default::default()
    };
    TennisApp::run(settings)
<<<<<<< HEAD
}
=======
}
>>>>>>> 95a3ad2 (Initial commit – COSMIC live‑score app (main + UI module))
