use meilisearch_sdk::client::Client as Meili;
pub use meilisearch_sdk::search::{SearchResults, Selectors};
pub use meilisearch_sdk::task_info::TaskInfo as Task;

mod meili_reqwest_client;
use meili_reqwest_client::ReqwestClient;

type Index = meilisearch_sdk::indexes::Index<ReqwestClient>;

pub type MeiliError = meilisearch_sdk::errors::Error;

#[derive(Debug, Clone)]
pub struct MeiliIndexer {
    pub meili: Meili<ReqwestClient>,
}

impl MeiliIndexer {
    /// # Errors
    /// If the address is invalid, creating the client will fail
    pub fn new(url: &str, api_key: &str) -> Result<Self, MeiliError> {
        Ok(Self {
            meili: Meili::new_with_client(
                url,
                Some(api_key),
                meili_reqwest_client::ReqwestClient::new(Some(api_key))?,
            ),
        })
    }
    /// # Errors
    /// Fails if the API can't be accessed
    async fn create_index(&self, idx_name: &str, key: &str) -> Result<Index, MeiliError> {
        if let Ok(idx) = self.meili.get_index(idx_name).await {
            println!("Using already-created index for {idx_name}");
            return Ok(idx);
        }
        let task = self.meili.create_index(idx_name, Some(key)).await?;

        // Wait for the task to complete
        let task = task.wait_for_completion(&self.meili, None, None).await?;
        println!("Created new index for {idx_name}");

        // Try to get the inner index if the task succeeded
        Ok(task.try_make_index(&self.meili).unwrap())
    }
    /// # Errors
    /// If the configured search URL is no good or another meili API problem occurs
    #[allow(clippy::too_many_lines)]
    pub async fn init_indices(&self) -> Result<(), MeiliError> {
        for idx in ["instance", "state", "save", "replay", "creator"] {
            self.meili
                .delete_index(idx)
                .await?
                .wait_for_completion(&self.meili, None, None)
                .await?;
        }

        let mut instances = self.create_index("instance", "instance_id").await?;
        instances.set_primary_key("instance_id").await?;
        instances
            .set_filterable_attributes([
                "work_platform",
                "work_creator",
                "work_id",
                "environment_core_name",
                "environment_core_version",
            ])
            .await?;
        instances
            .set_sortable_attributes([
                "work_name",
                "work_version",
                "work_platform",
                "work_created_on",
                "work_creator",
                "environment_framework",
                "environment_core_name",
                "environment_core_version",
                "environment_created_on",
                "instance_created_on",
            ])
            .await?;
        instances
            .set_ranking_rules([
                "words",
                "typo",
                "proximity",
                "attributeRank",
                "sort",
                "wordPosition",
                "exactness",
                "work_name:asc",
                "work_version:asc",
                "work_created_on:asc",
                "work_platform:asc",
                "instance_created_on:desc",
                "environment_created_on:desc",
            ])
            .await?;
        instances
            .set_typo_tolerance(&meilisearch_sdk::settings::TypoToleranceSettings {
                enabled: Some(true),
                disable_on_numbers: Some(true),
                ..Default::default()
            })
            .await?;
        let mut states = self.create_index("state", "state_id").await?;
        states.set_primary_key("state_id").await?;
        states
            .set_filterable_attributes([
                "work_platform",
                "creator_id",
                "instance_id",
                "work_name",
                "work_creator",
                "hidden",
            ])
            .await?;
        states
            .set_sortable_attributes([
                "work_name",
                "work_version",
                "work_platform",
                "work_creator",
                "creator_username",
                "creator_full_name",
                "state_name",
                "created_on",
            ])
            .await?;
        states
            .set_ranking_rules([
                "words",
                "typo",
                "proximity",
                "attributeRank",
                "sort",
                "wordPosition",
                "exactness",
                "created_on:desc",
                "environment_created_on:desc",
                "work_name:asc",
                "work_version:asc",
            ])
            .await?;
        states
            .set_typo_tolerance(&meilisearch_sdk::settings::TypoToleranceSettings {
                enabled: Some(true),
                disable_on_numbers: Some(true),
                ..Default::default()
            })
            .await?;
        let mut saves = self.create_index("save", "save_id").await?;
        saves.set_primary_key("save_id").await?;
        saves
            .set_filterable_attributes([
                "work_platform",
                "creator_id",
                "instance_id",
                "work_name",
                "work_creator",
                "hidden",
            ])
            .await?;
        saves
            .set_sortable_attributes([
                "work_name",
                "work_version",
                "work_platform",
                "work_creator",
                "creator_username",
                "creator_full_name",
                "save_short_desc",
                "created_on",
            ])
            .await?;
        saves
            .set_ranking_rules([
                "words",
                "typo",
                "proximity",
                "attributeRank",
                "sort",
                "wordPosition",
                "exactness",
                "created_on:desc",
                "environment_created_on:desc",
                "work_name:asc",
                "work_version:asc",
            ])
            .await?;
        saves
            .set_typo_tolerance(&meilisearch_sdk::settings::TypoToleranceSettings {
                enabled: Some(true),
                disable_on_numbers: Some(true),
                ..Default::default()
            })
            .await?;
        let mut replays = self.create_index("replay", "replay_id").await?;
        replays.set_primary_key("replay_id").await?;
        replays
            .set_filterable_attributes([
                "work_platform",
                "creator_id",
                "instance_id",
                "work_name",
                "work_creator",
                "hidden",
            ])
            .await?;
        replays
            .set_sortable_attributes([
                "work_name",
                "work_version",
                "work_platform",
                "work_creator",
                "creator_username",
                "creator_full_name",
                "replay_name",
                "created_on",
            ])
            .await?;
        replays
            .set_ranking_rules([
                "words",
                "typo",
                "proximity",
                "attributeRank",
                "sort",
                "wordPosition",
                "exactness",
                "created_on:desc",
                "environment_created_on:desc",
                "work_name:asc",
                "work_version:asc",
            ])
            .await?;
        replays
            .set_typo_tolerance(&meilisearch_sdk::settings::TypoToleranceSettings {
                enabled: Some(true),
                disable_on_numbers: Some(true),
                ..Default::default()
            })
            .await?;
        let mut creators = self.create_index("creator", "creator_id").await?;
        creators.set_primary_key("creator_id").await?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MeiliSearch {
    url: String,
    external_url: String,
    key: String,
    pub meili: Meili<ReqwestClient>,
}

impl MeiliSearch {
    /// # Errors
    /// If the address is invalid, creating the client will fail
    pub fn new(url: &str, external_url: &str, search_key: &str) -> Result<Self, MeiliError> {
        Ok(Self {
            url: url.to_string(),
            external_url: external_url.to_string(),
            key: search_key.to_string(),
            meili: Meili::new_with_client(
                url,
                Some(search_key),
                meili_reqwest_client::ReqwestClient::new(Some(search_key))?,
            ),
        })
    }
    #[must_use]
    pub fn frontend_data(&self) -> (&str, &str) {
        (&self.external_url, &self.key)
    }
    #[must_use]
    pub fn instances(&self) -> Index {
        self.meili.index("instance")
    }
    #[must_use]
    pub fn saves(&self) -> Index {
        self.meili.index("save")
    }
    #[must_use]
    pub fn states(&self) -> Index {
        self.meili.index("state")
    }
    #[must_use]
    pub fn replays(&self) -> Index {
        self.meili.index("replay")
    }
    #[must_use]
    pub fn creators(&self) -> Index {
        self.meili.index("creator")
    }
}
