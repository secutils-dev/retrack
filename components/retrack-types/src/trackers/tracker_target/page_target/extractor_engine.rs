use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Tracker's page target extractor engine (browser).
#[derive(Serialize, Deserialize, Debug, Copy, Clone, PartialEq, Eq, Hash, ToSchema)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum ExtractorEngine {
    Chromium,
    /// The engine was named `camoufox` before. Existing clients and exports still use that value.
    #[serde(alias = "camoufox")]
    Camoucat,
}

#[cfg(test)]
mod tests {
    use super::ExtractorEngine;
    use insta::assert_json_snapshot;

    #[test]
    fn serialization() -> anyhow::Result<()> {
        assert_json_snapshot!(ExtractorEngine::Camoucat, @r###"
        {
          "type": "camoucat"
        }
        "###);
        assert_json_snapshot!(ExtractorEngine::Chromium, @r###"
        {
          "type": "chromium"
        }
        "###);

        Ok(())
    }

    #[test]
    fn deserialization() -> anyhow::Result<()> {
        assert_eq!(
            serde_json::from_str::<ExtractorEngine>("{ \"type\": \"camoucat\" }")?,
            ExtractorEngine::Camoucat
        );

        assert_eq!(
            serde_json::from_str::<ExtractorEngine>("{ \"type\": \"camoufox\" }")?,
            ExtractorEngine::Camoucat
        );

        assert_eq!(
            serde_json::from_str::<ExtractorEngine>("{ \"type\": \"chromium\" }")?,
            ExtractorEngine::Chromium
        );

        Ok(())
    }
}
