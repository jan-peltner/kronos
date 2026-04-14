use kronos::browser::Browser;
use kronos::init::{Arg, Config, INTRO, RED, RESET, USAGE};

#[tokio::main]
async fn main() -> Result<(), fantoccini::error::CmdError> {
    let config = Config::load_and_parse();
    match Arg::parse() {
        Arg::Start => {
            println!("Starting tracking...")
        }
        Arg::Pause => {
            println!("Pausing tracking...")
        }
        Arg::Stop => {
            println!("Stopping tracking...")
        }
        Arg::Help => {
            println!("{INTRO}\n{USAGE}");
        }
    }

    let client = fantoccini::ClientBuilder::native()
        .connect("http://localhost:4444")
        .await
        .expect("Failed to connect to WebDriver");

    let url = url::Url::parse(&config.personio_host).or(url::Url::parse(
        format!("https://{}", &config.personio_host).as_str(),
    ))?;

    client.goto(url.as_str()).await?;

    let url = client.current_url().await?;
    let host = url.host_str().unwrap_or("");
    if host != "login.personio.com" {
        eprintln!("{RED}ERROR:{RESET} Expected redirect to login.personio.com, got {host}");
        std::process::exit(1);
    }

    client
        .find(fantoccini::Locator::Id("username"))
        .await?
        .send_keys(&config.user)
        .await?;

    client
        .find(fantoccini::Locator::Css("._button-login-id"))
        .await?
        .click()
        .await?;

    client
        .find(fantoccini::Locator::Id("password"))
        .await?
        .send_keys(&config.password)
        .await?;

    client
        .find(fantoccini::Locator::Css("._button-login-password"))
        .await?
        .click()
        .await?;

    Ok(())
}
