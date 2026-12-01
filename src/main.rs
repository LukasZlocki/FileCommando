use std::env;
use std::error::Error;
use std::path::PathBuf;

use file_commando::infrastructure::config_file::TomlConfigStore;
use file_commando::infrastructure::fs::StdFileSystem;
use file_commando::service::config_service::ConfigService;
use file_commando::service::navigation_service::NavigationService;
use file_commando::ui::app::App;

fn main() -> Result<(), Box<dyn Error>> {
    let settings = ConfigService::new(TomlConfigStore::new(config_path())).load()?;
    let start_dir = env::current_dir()?;

    let mut app = App::new(NavigationService::new(StdFileSystem), settings, start_dir)?;

    let mut terminal = ratatui::init();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result?;
    Ok(())
}

fn config_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("file_commando").join("config.toml")
}
