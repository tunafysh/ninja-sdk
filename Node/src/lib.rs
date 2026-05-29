#![deny(clippy::all)]

use napi::bindgen_prelude::Either as JSEither;
use napi::bindgen_prelude::Result;
use napi_derive::napi;
use ninja::common::types::ArmoryMetadata;
use ninja::common::types::FieldValue;
use ninja::{common::types::ShurikenState, manager::ShurikenManager};
use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

#[napi(object)]
pub struct DopedShurikenState {
  pub kind: String,
  pub message: Option<String>,
}

impl From<ShurikenState> for DopedShurikenState {
  fn from(state: ShurikenState) -> Self {
    match state {
      ShurikenState::Running => DopedShurikenState {
        kind: "running".to_string(),
        message: None,
      },
      ShurikenState::Idle => DopedShurikenState {
        kind: "idle".to_string(),
        message: None,
      },
      ShurikenState::Error(err) => DopedShurikenState {
        kind: "error".to_string(),
        message: Some(err),
      },
    }
  }
}

#[napi]
pub struct Manager {
  #[allow(dead_code)]
  inner: Arc<Mutex<ShurikenManager>>,
}

#[napi]
impl Manager {
  #[napi(factory)]
  pub async fn create() -> Result<Self> {
    let manager = ShurikenManager::new()
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(Self {
      inner: Arc::new(Mutex::new(manager)),
    })
  }

  #[napi]
  pub async fn start(&self, name: String) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .start(&name)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn stop(&self, name: String) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .stop(&name)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn list(
    &self,
    with_state: Option<bool>,
  ) -> Result<JSEither<Vec<(String, DopedShurikenState)>, Vec<String>>> {
    let manager = self.inner.lock().await;
    let status = manager
      .list(with_state.unwrap_or(false))
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;

    let status_clone = status.clone();
    if let Some(left) = status.left() {
      return Ok(JSEither::A(
        left
          .into_iter()
          .map(|(name, state)| (name, state.into()))
          .collect(),
      ));
    } else if let Some(right) = status_clone.right() {
      return Ok(JSEither::B(right));
    } else {
      return Err(napi::Error::from_reason(
        "Congratulations you broke quantum mechanics! :D".to_string(),
      ));
    }
  }

  #[napi]
  pub async fn install(&self, path: String) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .install(Path::new(&path))
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn remove(&self, name: String) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .remove(&name)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn configure(&self, name: String) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .configure(&name)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn save_config(&self, name: String, data: String) -> Result<()> {
    let manager = self.inner.lock().await;
    let partial_data: HashMap<String, String> =
      serde_json::from_str(&data).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    let data: HashMap<String, FieldValue> = partial_data
      .into_iter()
      .map(|(k, v)| (k, FieldValue::from(v)))
      .collect();
    manager
      .save_config(&name, data)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn lockpick(&self, name: String) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .lockpick(&name)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn refresh(&self) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .refresh()
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn get(&self, name: String) -> Result<String> {
    let manager = self.inner.lock().await;
    let result = manager
      .get(name)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;

    let formatted_result =
      serde_json::to_string_pretty(&result).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(formatted_result)
  }

  #[napi]
  pub async fn reset_engine(&self) -> Result<()> {
    let manager = self.inner.lock().await;
    manager
      .reset_engine()
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn forge(&self, path: String, metadata: String, output: Option<String>) -> Result<()> {
    let manager = self.inner.lock().await;
    let metadata: ArmoryMetadata =
      serde_json::from_str(&metadata).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    let output = output.map(PathBuf::from);
    manager
      .forge(metadata, PathBuf::from(path), output)
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(())
  }

  #[napi]
  pub async fn registry_get_all_shurikens(&self) -> Result<String> {
    let manager = self.inner.lock().await;
    let result = manager.registry_get_all_shurikens().await;

    let formatted_result =
      serde_json::to_string_pretty(&result).map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(formatted_result)
  }

  #[napi]
  pub async fn registry_get_shuriken(&self, name: String) -> Result<String> {
    let manager = self.inner.lock().await;
    let result = manager.registry_get_shuriken(name).await;
    if let Some(shuriken) = result {
      let formatted_result = serde_json::to_string_pretty(&shuriken)
        .map_err(|e| napi::Error::from_reason(e.to_string()))?;
      Ok(formatted_result)
    } else {
      Ok("".to_string())
    }
  }

  #[napi]
  pub async fn get_projects(&self) -> Result<Vec<String>> {
    let manager = self.inner.lock().await;
    let projects = manager
      .get_projects()
      .await
      .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(projects)
  }
}
