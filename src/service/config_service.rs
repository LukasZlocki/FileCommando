use crate::domain::error::DomainError;
use crate::domain::ports::ConfigStore;
use crate::domain::settings::Settings;

pub struct ConfigService<C: ConfigStore> {
    store: C,
}

impl<C: ConfigStore> ConfigService<C> {
    pub fn new(store: C) -> Self {
        Self { store }
    }

    pub fn load(&self) -> Result<Settings, DomainError> {
        self.store.load()
    }

    pub fn save(&self, settings: &Settings) -> Result<(), DomainError> {
        self.store.save(settings)
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<Settings, DomainError> {
        let mut settings = self.store.load()?;
        change(&mut settings);
        self.store.save(&settings)?;
        Ok(settings)
    }
}
