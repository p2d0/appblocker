use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug, Clone, Default)]
pub struct Rule {
    pub class: Option<String>,
    pub title: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Default)]
pub struct Config {
    #[serde(default)]
    pub rules: Vec<Rule>,
}

pub fn load_config() -> anyhow::Result<Config> {
    let mut config_path = dirs::config_dir().ok_or_else(|| anyhow::anyhow!("No config dir"))?;
    config_path.push("appblocker/config.toml");

    if !config_path.exists() {
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let default_config = r#"# AppBlocker Config
# [[rules]]
# class = "discord"
# [[rules]]
# title = "(?i).*youtube.*"
"#;
        fs::write(&config_path, default_config)?;
        return Ok(Config { rules: vec![] });
    }

    let content = fs::read_to_string(&config_path)?;
    let config: Config = toml::from_str(&content)?;
    Ok(config)
}

pub fn setup_hyprland_rules() -> anyhow::Result<()> {
    let mut rule_path = dirs::config_dir().ok_or_else(|| anyhow::anyhow!("No config dir"))?;
    rule_path.push("hypr/conf.d");
    std::fs::create_dir_all(&rule_path)?;
    rule_path.push("appblocker-windowrules.conf");

    let rules = r#"
windowrulev2 = float, class:^(appblocker-overlay)$
windowrulev2 = noanim, class:^(appblocker-overlay)$
windowrulev2 = nofocus, class:^(appblocker-overlay)$
windowrulev2 = pin, class:^(appblocker-overlay)$
windowrulev2 = noborder, class:^(appblocker-overlay)$
windowrulev2 = opacity 1.0 override 1.0 override, class:^(appblocker-overlay)$
"#;
    std::fs::write(&rule_path, rules)?;
    Ok(())
}
