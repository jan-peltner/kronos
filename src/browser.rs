use crate::init::Config;

pub struct Browser {
    client: fantoccini::Client,
    config: Config,
}

impl Browser {
    pub fn new(client: fantoccini::Client, config: Config) -> Self {
        Self { client, config }
    }

    pub async fn navigate(&self) -> Result<(), fantoccini::error::CmdError> {
        let url = url::Url::parse(&self.config.personio_host).or(url::Url::parse(
            format!("https://{}", &self.config.personio_host).as_str(),
        ))?;

        self.client.goto(url.as_str()).await?;

        let url = self.client.current_url().await?;
        let host = url.host_str().unwrap_or("");
        if host != "login.personio.com" {
            // eprintln!("{RED}ERROR:{RESET} Expected redirect to login.personio.com, got {host}");
            // std::process::exit(1);
        }
        Ok(())
    }

    pub async fn login(&self) -> Result<(), fantoccini::error::CmdError> {
        self.client
            .find(fantoccini::Locator::Id("username"))
            .await?
            .send_keys(&self.config.user)
            .await?;

        self.client
            .find(fantoccini::Locator::Css("._button-login-id"))
            .await?
            .click()
            .await?;

        self.client
            .find(fantoccini::Locator::Id("password"))
            .await?
            .send_keys(&self.config.password)
            .await?;

        self.client
            .find(fantoccini::Locator::Css("._button-login-password"))
            .await?
            .click()
            .await?;

        Ok(())
    }
}
