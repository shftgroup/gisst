use crate::{
    error,
    models::{
        Creator, CreatorReplayInfo, CreatorSaveInfo, CreatorStateInfo, Instance, InstanceWork,
        Replay, Save, State,
    },
};
pub use search_api::{MeiliError, MeiliIndexer, MeiliSearch, Task};

use sqlx::postgres::PgConnection;

const CHUNK_SIZE: usize = 10000;
/// # Errors
/// If the address is invalid, creating the client will fail
pub fn meili_indexer(url: &str, api_key: &str) -> Result<MeiliIndexer, error::SearchIndex> {
    MeiliIndexer::new(url, api_key).map_err(error::SearchIndex::Meili)
}
/// # Errors
/// If the address is invalid, creating the client will fail
pub fn meili_search(
    url: &str,
    external_url: &str,
    search_key: &str,
) -> Result<MeiliSearch, error::Search> {
    MeiliSearch::new(url, external_url, search_key).map_err(error::Search::Meili)
}
pub trait SearchIndexer {
    type IndexOut: std::fmt::Debug;
    fn upsert_instance(
        &self,
        conn: &mut PgConnection,
        instance: &Instance,
    ) -> impl std::future::Future<Output = Result<Self::IndexOut, error::SearchIndex>> + Send;
    fn upsert_save(
        &self,
        conn: &mut PgConnection,
        save: &Save,
    ) -> impl std::future::Future<Output = Result<Self::IndexOut, error::SearchIndex>> + Send;
    fn upsert_state(
        &self,
        conn: &mut PgConnection,
        state: &State,
    ) -> impl std::future::Future<Output = Result<Self::IndexOut, error::SearchIndex>> + Send;
    fn upsert_replay(
        &self,
        conn: &mut PgConnection,
        replay: &Replay,
    ) -> impl std::future::Future<Output = Result<Self::IndexOut, error::SearchIndex>> + Send;
    fn upsert_creator(
        &self,
        conn: &mut PgConnection,
        creator: &Creator,
    ) -> impl std::future::Future<Output = Result<Self::IndexOut, error::SearchIndex>> + Send;
    fn reindex(
        &self,
        conn: &mut PgConnection,
    ) -> impl std::future::Future<Output = Vec<Result<Self::IndexOut, error::SearchIndex>>> + Send;
}

impl SearchIndexer for MeiliIndexer {
    type IndexOut = Task;
    async fn upsert_instance(
        &self,
        conn: &mut PgConnection,
        instance: &Instance,
    ) -> Result<Self::IndexOut, error::SearchIndex> {
        let iw = InstanceWork::get_for_instance(conn, instance.instance_id).await?;
        self.meili
            .index("instance")
            .add_or_update(&[iw], Some("instance_id"))
            .await
            .map_err(crate::error::SearchIndex::from)
    }

    async fn upsert_save(
        &self,
        conn: &mut PgConnection,
        save: &Save,
    ) -> Result<Self::IndexOut, error::SearchIndex> {
        let infos = CreatorSaveInfo::get_for_save(conn, save).await?;
        self.meili
            .index("save")
            .add_or_update(&infos, Some("save_id"))
            .await
            .map_err(crate::error::SearchIndex::from)
    }

    async fn upsert_state(
        &self,
        conn: &mut PgConnection,
        state: &State,
    ) -> Result<Self::IndexOut, error::SearchIndex> {
        let info = CreatorStateInfo::get_for_state(conn, state).await?;
        self.meili
            .index("state")
            .add_or_update(&[info], Some("state_id"))
            .await
            .map_err(crate::error::SearchIndex::from)
    }

    async fn upsert_replay(
        &self,
        conn: &mut PgConnection,
        replay: &Replay,
    ) -> Result<Self::IndexOut, error::SearchIndex> {
        let info = CreatorReplayInfo::get_for_replay(conn, replay).await?;
        self.meili
            .index("replay")
            .add_or_update(&[info], Some("replay_id"))
            .await
            .map_err(crate::error::SearchIndex::from)
    }

    async fn upsert_creator(
        &self,
        _conn: &mut PgConnection,
        creator: &Creator,
    ) -> Result<Self::IndexOut, error::SearchIndex> {
        self.meili
            .index("save")
            .add_or_update(&[creator], Some("creator_id"))
            .await
            .map_err(crate::error::SearchIndex::from)
    }
    async fn reindex(
        &self,
        conn: &mut PgConnection,
    ) -> Vec<Result<Self::IndexOut, error::SearchIndex>> {
        use futures::StreamExt;
        if let Err(e) = self.init_indices().await {
            return vec![Err(error::SearchIndex::from(e))];
        }
        let mut outputs = Vec::with_capacity(128);
        let instances: Vec<_> = InstanceWork::get_stream(conn)
            .chunks(CHUNK_SIZE)
            .then(async |chunk| {
                let idx = self.meili.index("instance");
                idx.add_or_update(&(chunk), Some("instance_id"))
                    .await
                    .map_err(crate::error::SearchIndex::from)
            })
            .collect()
            .await;
        let saves: Vec<_> = CreatorSaveInfo::get_stream(conn)
            .chunks(CHUNK_SIZE)
            .then(async |chunk| {
                let idx = self.meili.index("save");
                idx.add_or_update(&(chunk), Some("save_id"))
                    .await
                    .map_err(crate::error::SearchIndex::from)
            })
            .collect()
            .await;
        let states: Vec<_> = CreatorStateInfo::get_stream(conn)
            .chunks(CHUNK_SIZE)
            .then(async |chunk| {
                let idx = self.meili.index("state");
                idx.add_or_update(&(chunk), Some("state_id"))
                    .await
                    .map_err(crate::error::SearchIndex::from)
            })
            .collect()
            .await;
        let replays: Vec<_> = CreatorReplayInfo::get_stream(conn)
            .chunks(CHUNK_SIZE)
            .then(async |chunk| {
                let idx = self.meili.index("replay");
                idx.add_or_update(&(chunk), Some("replay_id"))
                    .await
                    .map_err(crate::error::SearchIndex::from)
            })
            .collect()
            .await;
        let creators: Vec<_> = Creator::get_stream(conn)
            .chunks(CHUNK_SIZE)
            .then(async |chunk| {
                let idx = self.meili.index("creator");
                idx.add_or_update(&(chunk), Some("creator_id"))
                    .await
                    .map_err(crate::error::SearchIndex::from)
            })
            .collect()
            .await;
        outputs.extend(instances);
        outputs.extend(saves);
        outputs.extend(states);
        outputs.extend(replays);
        outputs.extend(creators);
        outputs
    }
}
