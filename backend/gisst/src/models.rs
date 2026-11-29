#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]

use serde::{Deserialize, Deserializer, Serialize, de};
use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};
use sqlx::postgres::{PgConnection, PgQueryResult};

use crate::{model_enums::Framework, search::SearchIndexer};
use serde_with::{base64::Base64, serde_as};
use uuid::Uuid;

use crate::error::{Action, Insert, RecordSQL, Table};

// empty_string_as_none taken from axum docs here: https://github.com/tokio-rs/axum/blob/main/examples/query-params-with-empty-strings/src/main.rs
/// Serde deserialization decorator to map empty Strings to None,
pub fn empty_string_as_none<'de, D, T>(de: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: fmt::Display,
{
    let opt = Option::<String>::deserialize(de)?;
    match opt.as_deref() {
        None | Some("") => Ok(None),
        Some(s) => FromStr::from_str(s).map_err(de::Error::custom).map(Some),
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Video {
    pub video_id: Uuid,
    pub file_id: Uuid, // File
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub creator_id: Uuid, // Creator
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Creator {
    pub creator_id: Uuid,
    pub creator_username: String,
    pub creator_full_name: String,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Environment {
    pub environment_id: Uuid,
    pub environment_name: String,
    pub environment_framework: Framework,
    pub environment_platform: String,
    pub environment_core_name: String,
    pub environment_core_version: String,
    pub environment_derived_from: Option<Uuid>,
    pub environment_config: Option<sqlx::types::JsonValue>,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub creator_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct File {
    pub file_id: Uuid,
    pub file_hash: String,
    pub file_filename: String,
    pub file_source_path: String,
    pub file_dest_path: String,
    pub file_size: i64, //PostgeSQL does not have native uint support
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub file_compressed_size: Option<i64>,
    pub creator_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Instance {
    pub instance_id: Uuid,
    pub work_id: Uuid,
    pub environment_id: Uuid,
    pub instance_config: Option<sqlx::types::JsonValue>,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub derived_from_instance: Option<Uuid>,
    pub derived_from_state: Option<Uuid>,
    pub creator_id: Option<Uuid>,
}

#[serde_as]
#[derive(Debug, Serialize, Deserialize)]
pub struct Screenshot {
    pub screenshot_id: Uuid,
    #[serde_as(as = "Base64")]
    pub screenshot_data: Vec<u8>,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub creator_id: Option<Uuid>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[sqlx(rename_all = "lowercase", type_name = "object_role")]
#[serde(rename_all = "lowercase")]
pub enum ObjectRole {
    Content,
    Dependency,
    Config,
}
impl FromStr for ObjectRole {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "content" => Ok(ObjectRole::Content),
            "dependency" => Ok(ObjectRole::Dependency),
            "config" => Ok(ObjectRole::Config),
            _ => Err("Attempting to convert ObjectRole that does not exist."),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[sqlx(rename_all = "lowercase", type_name = "core_file_role")]
#[serde(rename_all = "lowercase")]
pub enum CoreFileRole {
    Entrypoint,
    Dependency,
    Config,
    Native,
}
impl FromStr for CoreFileRole {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "entrypoint" => Ok(Self::Entrypoint),
            "dependency" => Ok(Self::Dependency),
            "config" => Ok(Self::Config),
            "native" => Ok(Self::Native),
            _ => Err("Attempting to convert ObjectRole that does not exist."),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InstanceObject {
    pub instance_id: Uuid,
    pub object_id: Uuid,
    pub object_role: ObjectRole,
    pub object_role_index: i32,
    pub instance_object_config: Option<sqlx::types::JsonValue>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Object {
    pub object_id: Uuid,
    pub file_id: Uuid,
    pub object_description: Option<String>,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub creator_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Replay {
    #[serde(default = "default_uuid")]
    pub replay_id: Uuid,
    pub replay_name: String,
    pub replay_description: String,
    pub instance_id: Uuid,
    pub creator_id: Uuid,
    pub replay_forked_from: Option<Uuid>,
    pub file_id: Uuid,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub hidden: bool,
    pub video_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Save {
    pub save_id: Uuid,
    pub instance_id: Uuid,
    pub save_short_desc: String,
    pub save_description: String,
    pub file_id: Uuid,
    pub creator_id: Uuid,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub state_derived_from: Option<Uuid>,
    pub save_derived_from: Option<Uuid>,
    pub replay_derived_from: Option<Uuid>,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    #[serde(default = "default_uuid")]
    pub state_id: Uuid,
    pub instance_id: Uuid,
    pub is_checkpoint: bool,
    pub file_id: Uuid,
    pub state_name: String,
    pub state_description: String,
    pub screenshot_id: Uuid,
    pub replay_id: Option<Uuid>,
    pub creator_id: Uuid,
    pub state_replay_index: Option<i32>,
    pub state_derived_from: Option<Uuid>,
    pub save_derived_from: Option<Uuid>,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub hidden: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Work {
    pub work_id: Uuid,
    pub work_name: String,
    pub work_version: String,
    pub work_platform: String,
    #[serde(default = "utc_datetime_now")]
    pub created_on: DateTime<Utc>,
    pub work_derived_from: Option<Uuid>,
    pub creator_id: Option<Uuid>,
}

#[serde_as]
#[derive(Debug, Serialize, Deserialize)]
pub struct CreatorStateInfo {
    pub work_id: Uuid,
    pub work_name: String,
    pub work_version: String,
    pub work_platform: String,
    pub work_creator: Option<Uuid>,
    pub state_id: Uuid,
    pub state_name: String,
    pub state_description: String,
    pub screenshot_id: Uuid,
    #[serde_as(as = "Base64")]
    pub screenshot_data: Vec<u8>,
    pub file_id: Uuid,
    pub instance_id: Uuid,
    pub created_on: DateTime<Utc>,
    pub creator_id: Uuid,
    pub creator_username: String,
    pub creator_full_name: String,
    pub environment_framework: Framework,
    pub environment_core_name: String,
    pub environment_core_version: String,
    pub environment_created_on: chrono::DateTime<chrono::Utc>,
    pub hidden: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreatorReplayInfo {
    pub work_id: Uuid,
    pub work_name: String,
    pub work_version: String,
    pub work_platform: String,
    pub work_creator: Option<Uuid>,
    pub replay_id: Uuid,
    pub replay_name: String,
    pub replay_description: String,
    pub file_id: Uuid,
    pub instance_id: Uuid,
    pub created_on: DateTime<Utc>,
    pub creator_id: Uuid,
    pub creator_username: String,
    pub creator_full_name: String,
    pub environment_framework: Framework,
    pub environment_core_name: String,
    pub environment_core_version: String,
    pub environment_created_on: chrono::DateTime<chrono::Utc>,
    pub hidden: bool,
    pub video_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreatorSaveInfo {
    pub work_id: Uuid,
    pub work_name: String,
    pub work_version: String,
    pub work_platform: String,
    pub work_creator: Option<Uuid>,
    pub save_id: Uuid,
    pub save_short_desc: String,
    pub save_description: String,
    pub file_id: Uuid,
    pub instance_id: Uuid,
    pub created_on: DateTime<Utc>,
    pub creator_id: Uuid,
    pub creator_username: String,
    pub creator_full_name: String,
    pub environment_framework: Framework,
    pub environment_core_name: String,
    pub environment_core_version: String,
    pub environment_created_on: chrono::DateTime<chrono::Utc>,
    pub hidden: bool,
}

impl CreatorSaveInfo {
    pub async fn get_for_save(conn: &mut PgConnection, save: &Save) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT work.work_id, work.work_name, work.work_version, work.work_platform, work.creator_id as work_creator,
                      save_id, save_short_desc, save_description,
                      file_id, instance_save.instance_id, save.created_on, creator.creator_id,
                      creator.creator_username, creator.creator_full_name,
                      environment.environment_framework as "environment_framework:_",
                      environment.environment_core_name, environment.environment_core_version, environment.created_on as environment_created_on, save.hidden
               FROM instance_save
                    JOIN save USING (save_id)
                    JOIN instance ON (instance_save.instance_id = instance.instance_id)
                    JOIN work ON (work.work_id = instance.work_id)
                    JOIN creator ON (save.creator_id = creator.creator_id)
                    JOIN environment ON (environment.environment_id = instance.environment_id)
               WHERE save.save_id = $1
               LIMIT 1000"#,
            save.save_id
        )
        .fetch_all(conn)
        .await
    }
    pub fn get_stream(conn: &mut sqlx::PgConnection) -> impl futures::Stream<Item = Self> {
        use futures::StreamExt;
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.creator_id as work_creator,
                      save_id, save_short_desc, save_description,
                      file_id, instance_id, save.created_on, creator.creator_id,
                      creator.creator_username, creator.creator_full_name,
                      environment.environment_framework as "environment_framework:_",
                      environment.environment_core_name, environment.environment_core_version, environment.created_on as environment_created_on, save.hidden
               FROM work
                    JOIN instance USING (work_id)
                    JOIN save USING (instance_id)
                    JOIN creator ON (save.creator_id = creator.creator_id)
                    JOIN environment ON (environment.environment_id = instance.environment_id)"#
        ).fetch(conn).filter_map(|f| futures::future::ready(f.ok()))
    }
}
impl CreatorStateInfo {
    pub async fn get_for_state(conn: &mut PgConnection, state: &State) -> sqlx::Result<Self> {
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.creator_id as work_creator,
                      state_id, state_name, state_description, state.screenshot_id, screenshot.screenshot_data,
                      file_id, instance_id, state.created_on, creator.creator_id,
                      creator.creator_username, creator.creator_full_name,
                      environment.environment_framework as "environment_framework:_",
                      environment.environment_core_name, environment.environment_core_version, environment.created_on as environment_created_on, state.hidden
               FROM work
                    JOIN instance USING (work_id)
                    JOIN state USING (instance_id)
                    JOIN creator ON (state.creator_id = creator.creator_id)
                    JOIN screenshot ON (screenshot.screenshot_id = state.screenshot_id)
                    JOIN environment ON (environment.environment_id = instance.environment_id)
               WHERE state.state_id = $1"#,
            state.state_id
        ).fetch_one(conn).await
    }
    pub fn get_stream(conn: &mut sqlx::PgConnection) -> impl futures::Stream<Item = Self> {
        use futures::StreamExt;
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.creator_id as work_creator,
                      state_id, state_name, state_description, state.screenshot_id, screenshot.screenshot_data,
                      file_id, instance_id, state.created_on, creator.creator_id,
                      creator.creator_username, creator.creator_full_name,
                      environment.environment_framework as "environment_framework:_",
                      environment.environment_core_name, environment.environment_core_version, environment.created_on as environment_created_on, state.hidden
               FROM work
                    JOIN instance USING (work_id)
                    JOIN state USING (instance_id)
                    JOIN creator ON (state.creator_id = creator.creator_id)
                    JOIN screenshot ON (screenshot.screenshot_id = state.screenshot_id)
                    JOIN environment ON (environment.environment_id = instance.environment_id)"#
        ).fetch(conn).filter_map(|f| futures::future::ready(f.ok()))
    }
}
impl CreatorReplayInfo {
    pub async fn get_for_replay(conn: &mut PgConnection, replay: &Replay) -> sqlx::Result<Self> {
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.creator_id as work_creator,
                      replay_id, replay_name, replay_description,
                      file_id, instance_id, replay.created_on, creator.creator_id,
                      creator.creator_username, creator.creator_full_name,
                      environment.environment_framework as "environment_framework:_",
                      environment.environment_core_name, environment.environment_core_version, environment.created_on as environment_created_on, replay.hidden, replay.video_id
               FROM work
                    JOIN instance USING (work_id)
                    JOIN replay USING (instance_id)
                    JOIN creator ON (replay.creator_id = creator.creator_id)
                    JOIN environment ON (environment.environment_id = instance.environment_id)
               WHERE replay.replay_id = $1"#,
            replay.replay_id
        ).fetch_one(conn).await
    }
    pub fn get_stream(conn: &mut sqlx::PgConnection) -> impl futures::Stream<Item = Self> {
        use futures::StreamExt;
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.creator_id as work_creator,
                      replay_id, replay_name, replay_description,
                      file_id, instance_id, replay.created_on, creator.creator_id,
                      creator.creator_username, creator.creator_full_name,
                      environment.environment_framework as "environment_framework:_",
                      environment.environment_core_name, environment.environment_core_version, environment.created_on as environment_created_on, replay.hidden, replay.video_id
               FROM work
                    JOIN instance USING (work_id)
                    JOIN replay USING (instance_id)
                    JOIN creator ON (replay.creator_id = creator.creator_id)
                    JOIN environment ON (environment.environment_id = instance.environment_id)"#
        ).fetch(conn).filter_map(|f| futures::future::ready(f.ok()))
    }
}

impl Creator {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT * FROM creator WHERE creator_id = $1
            "#,
            id
        )
        .fetch_optional(conn)
        .await
    }
    pub fn get_stream(conn: &mut sqlx::PgConnection) -> impl futures::Stream<Item = Self> {
        use futures::StreamExt;
        sqlx::query_as!(Self, r#"SELECT * FROM creator"#)
            .fetch(conn)
            .filter_map(|f| futures::future::ready(f.ok()))
    }
    pub async fn insert(
        conn: &mut PgConnection,
        model: Creator,
        indexer: &impl SearchIndexer,
    ) -> Result<Self, Insert> {
        let record = sqlx::query_as!(
            Self,
            r#"INSERT INTO creator VALUES($1, $2, $3, $4) RETURNING *
            "#,
            model.creator_id,
            model.creator_username,
            model.creator_full_name,
            model.created_on
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Creator,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_creator(conn, &record).await?;
        Ok(record)
    }
}
impl Video {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT * FROM video WHERE video_id = $1
            "#,
            id
        )
        .fetch_optional(conn)
        .await
    }
    pub async fn insert(conn: &mut PgConnection, model: Self) -> Result<Self, Insert> {
        let record = sqlx::query_as!(
            Self,
            r#"INSERT INTO video VALUES($1, $2, $3, $4) RETURNING *
            "#,
            model.video_id,
            model.file_id,
            model.created_on,
            model.creator_id
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Video,
            action: Action::Insert,
            source: e,
        })?;
        Ok(record)
    }
}
impl File {
    pub async fn get_by_hash(conn: &mut PgConnection, hash: &str) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM file WHERE file_hash = $1"#, hash)
            .fetch_optional(conn)
            .await
    }
}

impl File {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM file WHERE file_id = $1"#, id)
            .fetch_optional(conn)
            .await
    }

    pub async fn insert(conn: &mut PgConnection, model: File) -> Result<Self, Insert> {
        sqlx::query_as!(
            Self,
            r#"INSERT INTO file VALUES($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING *
            "#,
            model.file_id,
            model.file_hash,
            model.file_filename,
            model.file_source_path,
            model.file_dest_path,
            model.file_size,
            model.created_on,
            model.file_compressed_size,
            model.creator_id
        )
        .fetch_one(conn)
        .await
        .map_err(|e| {
            Insert::Sql(RecordSQL {
                table: Table::File,
                action: Action::Insert,
                source: e,
            })
        })
    }
}

impl Instance {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM instance WHERE instance_id = $1"#, id)
            .fetch_optional(conn)
            .await
    }

    pub async fn insert(
        conn: &mut PgConnection,
        model: Instance,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<Self, Insert> {
        let record = sqlx::query_as!(
            Instance,
            r#"INSERT INTO instance VALUES($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *"#,
            model.instance_id,
            model.environment_id,
            model.work_id,
            model.instance_config,
            model.created_on,
            model.derived_from_instance,
            model.derived_from_state,
            model.creator_id
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Instance,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_instance(conn, &record).await?;
        Ok(record)
    }
}

impl Instance {
    pub async fn get_all_for_work_id(
        conn: &mut PgConnection,
        work_id: Uuid,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT * FROM instance WHERE work_id = $1"#,
            work_id
        )
        .fetch_all(conn)
        .await
    }
    pub async fn get_all_for_environment_id(
        conn: &mut PgConnection,
        environment_id: Uuid,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT * FROM instance WHERE environment_id = $1"#,
            environment_id
        )
        .fetch_all(conn)
        .await
    }
}

impl Environment {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT environment_id, environment_name,
                  environment_framework as "environment_framework:_",
                  environment_platform,
                  environment_core_name, environment_core_version,
                  environment_derived_from, environment_config, created_on, creator_id
               FROM environment
               WHERE environment_id = $1"#,
            id
        )
        .fetch_optional(conn)
        .await
    }

    pub async fn get_for_core(
        conn: &mut PgConnection,
        core_name: &str,
        core_version: &str,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT environment_id, environment_name,
                  environment_framework as "environment_framework:_",
                  environment_platform,
                  environment_core_name, environment_core_version,
                  environment_derived_from, environment_config, created_on, creator_id
               FROM environment
               WHERE environment_core_name = $1
                 AND environment_core_version = $2"#,
            core_name,
            core_version
        )
        .fetch_all(conn)
        .await
    }
    pub async fn insert(conn: &mut PgConnection, model: Environment) -> Result<Self, Insert> {
        sqlx::query_as!(
            Self,
            r#"INSERT INTO environment
               VALUES($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
               RETURNING environment_id, environment_name,
                  environment_framework as "environment_framework:_",
                  environment_platform,
                  environment_core_name, environment_core_version,
                  environment_derived_from, environment_config, created_on, creator_id"#,
            model.environment_id,
            model.environment_name,
            model.environment_framework as _,
            model.environment_core_name,
            model.environment_core_version,
            model.environment_derived_from,
            model.environment_config,
            model.created_on,
            model.environment_platform,
            model.creator_id
        )
        .fetch_one(conn)
        .await
        .map_err(|e| {
            Insert::Sql(RecordSQL {
                table: Table::Environment,
                action: Action::Insert,
                source: e,
            })
        })
    }
}

impl Object {
    pub async fn get_by_hash(conn: &mut PgConnection, hash: &str) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT object.* FROM object JOIN file USING(file_id) WHERE file.file_hash = $1"#,
            hash
        )
        .fetch_optional(conn)
        .await
    }
}

impl Object {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM object WHERE object_id = $1"#, id)
            .fetch_optional(conn)
            .await
    }

    pub async fn insert(conn: &mut PgConnection, object: Object) -> Result<Self, Insert> {
        // Note: the "!" following the AS statements after RETURNING are forcing not-null status on those fields
        // from: https://docs.rs/sqlx/latest/sqlx/macro.query.html#type-overrides-output-columns
        sqlx::query_as!(
            Object,
            r#"INSERT INTO object VALUES ($1, $2, $3, current_timestamp) RETURNING *"#,
            object.object_id,
            object.file_id,
            object.object_description
        )
        .fetch_one(conn)
        .await
        .map_err(|e| {
            Insert::Sql(RecordSQL {
                table: Table::Object,
                action: Action::Insert,
                source: e,
            })
        })
    }
}

impl Object {
    pub async fn link_object_to_instance(
        conn: &mut PgConnection,
        object_id: Uuid,
        instance_id: Uuid,
        role: ObjectRole,
        role_index: u16,
    ) -> sqlx::Result<PgQueryResult> {
        sqlx::query!(
            r#"INSERT INTO instanceObject VALUES ($1, $2, $3, null, $4)"#,
            instance_id,
            object_id,
            role as _,
            i32::from(role_index)
        )
        .execute(conn)
        .await
    }

    pub async fn get_object_instance_by_ids(
        conn: &mut PgConnection,
        object_id: Uuid,
        instance_id: Uuid,
    ) -> sqlx::Result<Option<InstanceObject>> {
        sqlx::query_as!(
            InstanceObject,
            r#"SELECT object_id, instance_id, instance_object_config,
                  object_role as "object_role:_", object_role_index
               FROM instanceObject
               WHERE object_id = $1 AND instance_id = $2"#,
            object_id,
            instance_id
        )
        .fetch_optional(conn)
        .await
    }
}

impl Replay {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM replay WHERE replay_id = $1"#, id,)
            .fetch_optional(conn)
            .await
    }
    pub async fn get_all_for_instance(
        conn: &mut PgConnection,
        id: Uuid,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM replay WHERE instance_id=$1"#, id)
            .fetch_all(conn)
            .await
    }
    pub async fn set_hidden(
        conn: &mut PgConnection,
        id: Uuid,
        state: bool,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<(), Insert> {
        let replay = sqlx::query_as!(
            Self,
            "UPDATE replay SET hidden=$2 WHERE replay_id=$1 RETURNING *",
            id,
            state
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Replay,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_replay(conn, &replay).await?;
        Ok(())
    }

    pub async fn attach_video(
        conn: &mut PgConnection,
        replay_id: Uuid,
        video_id: Uuid,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<(), Insert> {
        let replay = sqlx::query_as!(
            Self,
            r#"UPDATE replay
               SET video_id=$2
               WHERE replay_id=$1 AND video_id IS NULL
               RETURNING *"#,
            replay_id,
            video_id
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Replay,
            action: Action::Update,
            source: e,
        })?;
        indexer.upsert_replay(conn, &replay).await?;
        Ok(())
    }

    pub async fn insert(
        conn: &mut PgConnection,
        model: Self,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<Self, Insert> {
        let record = sqlx::query_as!(
            Replay,
            r#"INSERT INTO replay VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING *"#,
            model.replay_id,
            model.replay_name,
            model.replay_description,
            model.instance_id,
            model.creator_id,
            model.replay_forked_from,
            model.file_id,
            model.created_on,
            model.hidden,
            model.video_id
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Replay,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_replay(conn, &record).await?;
        Ok(record)
    }
}

impl Save {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM save WHERE save_id = $1"#, id)
            .fetch_optional(conn)
            .await
    }
    pub async fn get_all_for_instance(
        conn: &mut PgConnection,
        id: Uuid,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM save WHERE instance_id=$1"#, id)
            .fetch_all(conn)
            .await
    }
    pub async fn set_hidden(
        conn: &mut PgConnection,
        id: Uuid,
        state: bool,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<(), Insert> {
        let save = sqlx::query_as!(
            Self,
            "UPDATE save SET hidden=$2 WHERE save_id=$1 RETURNING *",
            id,
            state
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Save,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_save(conn, &save).await?;
        Ok(())
    }
    pub async fn insert(
        conn: &mut PgConnection,
        model: Self,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<Self, Insert> {
        let result =         // First, insert the new save
        sqlx::query_as!(
            Self,
            r#"INSERT INTO save VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING *"#,
            model.save_id,
            model.instance_id,
            model.save_short_desc,
            model.save_description,
            model.file_id,
            model.creator_id,
            model.created_on,
            model.state_derived_from,
            model.save_derived_from,
            model.replay_derived_from,
            model.hidden,
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Save,
            action: Action::Insert,
            source: e,
        })?;
        /* ensure instance_save is updated! if this is derived from
         * another save, copy over all the records, and also make sure
         * this instance is linked to this save */
        if let Some(save_parent_id) = model.save_derived_from {
            let parent_instances: Vec<Uuid> = sqlx::query_scalar!(
                r#"SELECT instance_id FROM save WHERE save_id=$1"#,
                save_parent_id
            )
            .fetch_all(conn.as_mut())
            .await
            .map_err(|e| RecordSQL {
                table: Table::Save,
                action: Action::Insert,
                source: e,
            })?;
            let save_count = i32::try_from(parent_instances.len()).unwrap_or_else(|_e| {
                tracing::error!(
                    "Single sram has {} instances, which is more than 2^16; instances won't be copied over", parent_instances.len()
                );
                0
            });
            if save_count > 0 {
                sqlx::query!(
                    r#"INSERT INTO instance_save (instance_id, save_id)
                     SELECT * FROM UNNEST($1::uuid[], array_fill($2::uuid, array[$3]::integer[])::uuid[])"#,
                    &parent_instances,
                    model.save_id,
                    save_count
                )
                    .execute(conn.as_mut())
                    .await
                    .map_err(|e| RecordSQL {
                        table: Table::Save,
                        action: Action::Insert,
                        source: e,
                    })?;
            }
        }
        sqlx::query!(
            r#"INSERT INTO instance_save (instance_id, save_id) VALUES ($1, $2)"#,
            model.instance_id,
            model.save_id
        )
        .execute(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::Save,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_save(conn, &result).await?;
        Ok(result)
    }
    pub async fn get_by_hash(conn: &mut PgConnection, hash: &str) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT
            save.*
            FROM save
            JOIN file USING (file_id)
            WHERE file.file_hash = $1
            "#,
            hash
        )
        .fetch_optional(conn)
        .await
    }
}

impl State {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM state WHERE state_id = $1"#, id,)
            .fetch_optional(conn)
            .await
    }

    pub async fn get_all_for_instance(
        conn: &mut PgConnection,
        id: Uuid,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM state WHERE instance_id=$1"#, id)
            .fetch_all(conn)
            .await
    }

    pub async fn insert(
        conn: &mut PgConnection,
        state: Self,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<Self, Insert> {
        let record = sqlx::query_as!(
            State,
            r#"INSERT INTO state VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
               RETURNING *"#,
            state.state_id,
            state.instance_id,
            state.is_checkpoint,
            state.file_id,
            state.state_name,
            state.state_description,
            state.screenshot_id,
            state.replay_id,
            state.creator_id,
            state.state_replay_index,
            state.state_derived_from,
            state.created_on,
            state.save_derived_from,
            state.hidden
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::State,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_state(conn, &record).await?;
        Ok(record)
    }

    pub async fn set_hidden(
        conn: &mut PgConnection,
        id: Uuid,
        state: bool,
        indexer: &impl crate::search::SearchIndexer,
    ) -> Result<(), Insert> {
        let ret = sqlx::query_as!(
            Self,
            "UPDATE state SET hidden=$2 WHERE state_id=$1 RETURNING *",
            id,
            state
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::State,
            action: Action::Insert,
            source: e,
        })?;
        indexer.upsert_state(conn, &ret).await?;
        Ok(())
    }
}

impl State {
    pub async fn get_by_hash(conn: &mut PgConnection, hash: &str) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT state.* FROM state JOIN file USING (file_id) WHERE file.file_hash = $1"#,
            hash
        )
        .fetch_optional(conn)
        .await
    }
}

impl Work {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM work WHERE work_id = $1"#, id)
            .fetch_optional(conn)
            .await
    }
    pub async fn get_by_metadata(
        conn: &mut PgConnection,
        work_name: &str,
        work_version: &str,
        work_platform: &str,
    ) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM work WHERE work_name = $1 AND work_version = $2 AND work_platform = $3"#, work_name, work_version, work_platform)
            .fetch_optional(conn)
            .await
    }

    pub async fn insert(conn: &mut PgConnection, work: Self) -> Result<Self, Insert> {
        sqlx::query_as!(
            Work,
            r#"INSERT INTO work VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *"#,
            work.work_id,
            work.work_name,
            work.work_version,
            work.work_platform,
            work.created_on,
            work.work_derived_from,
            work.creator_id
        )
        .fetch_one(conn)
        .await
        .map_err(|e| {
            Insert::Sql(RecordSQL {
                table: Table::Work,
                action: Action::Insert,
                source: e,
            })
        })
    }
}

impl Work {
    pub async fn get_by_name(conn: &mut PgConnection, name: &str) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(Self, r#"SELECT * FROM work WHERE work_name = $1"#, name)
            .fetch_all(conn)
            .await
    }

    pub async fn get_works_for_platform(
        conn: &mut PgConnection,
        platform: &str,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT * FROM work WHERE work_platform = $1"#,
            platform
        )
        .fetch_all(conn)
        .await
    }
}

impl Screenshot {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Screenshot,
            r#" SELECT * FROM screenshot WHERE screenshot_id = $1"#,
            id
        )
        .fetch_optional(conn)
        .await
    }

    pub async fn insert(conn: &mut PgConnection, model: Self) -> Result<Self, Insert> {
        sqlx::query_as!(
            Screenshot,
            r#"INSERT INTO screenshot VALUES ($1, $2, $3, $4) RETURNING *"#,
            model.screenshot_id,
            model.screenshot_data,
            model.created_on,
            model.creator_id
        )
        .fetch_one(conn)
        .await
        .map_err(|e| {
            Insert::Sql(RecordSQL {
                table: Table::Screenshot,
                action: Action::Insert,
                source: e,
            })
        })
    }
}

#[must_use]
pub fn default_uuid() -> Uuid {
    Uuid::new_v4()
}

#[must_use]
fn utc_datetime_now() -> DateTime<Utc> {
    Utc::now()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InstanceWork {
    pub work_id: Uuid,
    pub work_name: String,
    pub work_version: String,
    pub work_platform: String,
    pub work_created_on: chrono::DateTime<chrono::Utc>,
    pub work_creator: Option<Uuid>,
    pub work_derived_from: Option<Uuid>,
    pub instance_id: Uuid,
    pub instance_created_on: chrono::DateTime<chrono::Utc>,
    pub environment_name: String,
    pub environment_framework: Framework,
    pub environment_core_name: String,
    pub environment_core_version: String,
    pub environment_created_on: chrono::DateTime<chrono::Utc>,
}

impl InstanceWork {
    pub fn get_stream(conn: &mut sqlx::PgConnection) -> impl futures::Stream<Item = Self> {
        use futures::StreamExt;
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.created_on as work_created_on, work.creator_id as work_creator, work.work_derived_from as work_derived_from,
instance_id, instance.created_on as instance_created_on,
environment_name, environment_framework as "environment_framework:_", environment_core_name, environment_core_version, environment.created_on as environment_created_on
               FROM instance JOIN environment USING (environment_id) JOIN work USING (work_id)"#
        )
        .fetch(conn)
        .filter_map(|f| futures::future::ready(f.ok()))
    }
    pub async fn get_for_instance(
        conn: &mut sqlx::PgConnection,
        instance_id: Uuid,
    ) -> sqlx::Result<Self> {
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.created_on as work_created_on, work.creator_id as work_creator, work.work_derived_from as work_derived_from,
instance_id, instance.created_on as instance_created_on,
environment_name, environment_framework as "environment_framework:_", environment_core_name, environment_core_version, environment.created_on as environment_created_on
               FROM instance JOIN environment USING (environment_id) JOIN work USING (work_id) WHERE instance_id=$1"#,
            instance_id
        )
        .fetch_one(conn)
        .await
    }
    pub fn get_for_file_hash(
        conn: &mut PgConnection,
        md5: &str,
    ) -> impl futures::Stream<Item = Self> {
        use futures::StreamExt;
        sqlx::query_as!(
            Self,
            r#"SELECT work_id, work_name, work_version, work_platform, work.created_on as work_created_on, work.creator_id as work_creator, work.work_derived_from as work_derived_from,
instance_id, instance.created_on as instance_created_on,
environment_name, environment_framework as "environment_framework:_", environment_core_name, environment_core_version, environment.created_on as environment_created_on
               FROM instance JOIN environment USING (environment_id) JOIN work USING (work_id) JOIN instanceObject USING(instance_id) JOIN object USING(object_id) JOIN file USING(file_id)
               WHERE file.file_hash = $1"#, md5
        )
        .fetch(conn)
        .filter_map(|f| futures::future::ready(f.ok()))
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Core {
    pub core_name: String,
    pub core_version: String,
    pub core_metadata: sqlx::types::JsonValue,
    pub core_platform: String,
    pub created_on: chrono::DateTime<chrono::Utc>,
}

impl Core {
    pub async fn get_latest(conn: &mut sqlx::PgConnection) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(Self,r#"SELECT DISTINCT ON (core_name, core_platform) core_name, core_version, core_metadata, core_platform, created_on
FROM core
ORDER BY core_name, core_platform, created_on DESC"#).fetch_all(conn).await
    }
    pub async fn get_versions(
        conn: &mut sqlx::PgConnection,
        core_name: &str,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT core_name, core_version, core_metadata, core_platform, created_on
FROM core
WHERE core_name=$1
ORDER BY created_on DESC"#,
            core_name
        )
        .fetch_all(conn)
        .await
    }
    pub async fn get(
        conn: &mut sqlx::PgConnection,
        name: &str,
        version: &str,
        platform: &str,
    ) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT core_name, core_version, core_metadata, core_platform, created_on
FROM core
WHERE core_name = $1 AND core_version = $2 AND core_platform = $3"#,
            name,
            version,
            platform
        )
        .fetch_optional(conn)
        .await
    }
    pub async fn insert(conn: &mut sqlx::PgConnection, core: Self) -> Result<Self, Insert> {
        sqlx::query_as!(
            Self,
            r#"INSERT INTO core VALUES ($1, $2, $3, $4, $5) RETURNING *"#,
            core.core_name,
            core.core_version,
            core.core_metadata,
            core.created_on,
            core.core_platform
        )
        .fetch_one(conn)
        .await
        .map_err(|e| {
            Insert::Sql(RecordSQL {
                table: Table::Core,
                action: Action::Insert,
                source: e,
            })
        })
    }
    pub async fn link_file(
        conn: &mut sqlx::PgConnection,
        name: &str,
        version: &str,
        role: CoreFileRole,
        idx: u16,
        file_id: Uuid,
    ) -> sqlx::Result<PgQueryResult> {
        sqlx::query!(
            r#"INSERT INTO core_file VALUES ($1, $2, $3, $4, $5)"#,
            name,
            version,
            file_id,
            role as _,
            i32::from(idx)
        )
        .execute(conn)
        .await
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CoreFileLink {
    pub core_name: String,
    pub core_version: String,
    pub core_role: CoreFileRole,
    pub core_role_index: i32,
    pub file_hash: String,
    pub file_filename: String,
    pub file_source_path: String,
    pub file_dest_path: String,
}

impl CoreFileLink {
    pub async fn get_all_for_core(
        conn: &mut sqlx::PgConnection,
        core_name: &str,
        core_version: &str,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT core_name, core_version, core_file.core_role as "core_role:_",
                   core_file.core_role_index,
                   file.file_hash, file.file_filename,
                   file.file_source_path, file.file_dest_path
               FROM core_file
               JOIN file USING(file_id)
               WHERE core_name = $1 AND core_version = $2 "#,
            core_name,
            core_version
        )
        .fetch_all(conn)
        .await
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ObjectLink {
    pub object_id: Uuid,
    pub object_role: ObjectRole,
    pub object_role_index: i32,
    pub file_hash: String,
    pub file_filename: String,
    pub file_source_path: String,
    pub file_dest_path: String,
}

impl ObjectLink {
    pub async fn get_all_for_instance_id(
        conn: &mut sqlx::PgConnection,
        id: Uuid,
    ) -> sqlx::Result<Vec<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT object_id, instanceObject.object_role as "object_role:_",
                   instanceObject.object_role_index,
                   file.file_hash, file.file_filename,
                   file.file_source_path, file.file_dest_path
               FROM object
               JOIN instanceObject USING(object_id)
               JOIN instance USING(instance_id)
               JOIN file USING(file_id)
               WHERE instance_id = $1"#,
            id
        )
        .fetch_all(conn)
        .await
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReplayLink {
    pub replay_id: Uuid,
    pub replay_name: String,
    pub replay_description: String,
    pub instance_id: Uuid,
    pub creator_id: Uuid,
    pub replay_forked_from: Option<Uuid>,
    pub created_on: Option<chrono::DateTime<chrono::Utc>>,
    pub hidden: bool,
    pub video_id: Option<Uuid>,
    pub video_file_dest_path: Option<String>,
    pub file_id: Uuid,
    pub file_hash: String,
    pub file_filename: String,
    pub file_source_path: String,
    pub file_dest_path: String,
}
impl ReplayLink {
    pub async fn get_by_id(conn: &mut sqlx::PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT replay.*, video_file.file_dest_path as "video_file_dest_path?",
                      file.file_hash, file.file_filename,
                      file.file_source_path, file.file_dest_path
               FROM replay
               JOIN file USING(file_id) LEFT OUTER JOIN video USING(video_id) LEFT OUTER JOIN file as video_file ON (video.file_id = video_file.file_id)
               WHERE replay_id = $1"#,
            id,
        )
        .fetch_optional(conn)
        .await
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StateLink {
    pub state_id: Uuid,
    pub instance_id: Uuid,
    pub is_checkpoint: bool,
    pub state_name: String,
    pub state_description: String,
    pub screenshot_id: Option<Uuid>,
    pub replay_id: Option<Uuid>,
    pub creator_id: Option<Uuid>,
    pub state_replay_index: Option<i32>,
    pub state_derived_from: Option<Uuid>,
    pub save_derived_from: Option<Uuid>,
    pub created_on: Option<chrono::DateTime<chrono::Utc>>,
    pub file_id: Uuid,
    pub file_hash: String,
    pub file_filename: String,
    pub file_source_path: String,
    pub file_dest_path: String,
    pub hidden: bool,
}
impl StateLink {
    pub async fn get_by_id(conn: &mut sqlx::PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT state.*,
                      file.file_hash, file.file_filename,
                      file.file_source_path, file.file_dest_path
               FROM state
               JOIN file USING(file_id)
               WHERE state_id = $1"#,
            id,
        )
        .fetch_optional(conn)
        .await
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveLink {
    pub save_id: Uuid,
    pub instance_id: Uuid,
    pub save_short_desc: String,
    pub save_description: String,
    pub creator_id: Uuid,
    pub save_derived_from: Option<Uuid>,
    pub state_derived_from: Option<Uuid>,
    pub replay_derived_from: Option<Uuid>,
    pub created_on: Option<chrono::DateTime<chrono::Utc>>,
    pub file_id: Uuid,
    pub file_hash: String,
    pub file_filename: String,
    pub file_source_path: String,
    pub file_dest_path: String,
    pub hidden: bool,
}

impl SaveLink {
    pub async fn get_by_id(
        conn: &mut sqlx::PgConnection,
        save_id: Uuid,
    ) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT save.*,
                      file.file_hash, file.file_filename,
                      file.file_source_path, file.file_dest_path
               FROM save
               JOIN file USING(file_id)
               WHERE save_id = $1"#,
            save_id,
        )
        .fetch_optional(conn)
        .await
    }
    pub async fn get_by_ids(
        conn: &mut sqlx::PgConnection,
        save_ids: &[Uuid],
    ) -> sqlx::Result<Vec<Self>> {
        let mut results = sqlx::query_as!(
            Self,
            r#"SELECT save.*,
                      file.file_hash, file.file_filename,
                      file.file_source_path, file.file_dest_path
               FROM save
               JOIN file USING(file_id)
               WHERE save_id = ANY($1)"#,
            save_ids,
        )
        .fetch_all(conn)
        .await?;
        results.sort_by_key(|save| save_ids.iter().position(|sid| *sid == save.save_id));
        Ok(results)
    }
}

#[allow(clippy::too_many_arguments)]
#[tracing::instrument(skip(conn))]
pub async fn insert_file_object(
    conn: &mut sqlx::PgConnection,
    storage_root: &str,
    depth: u8,
    path: &std::path::Path,
    filename_override: Option<String>,
    object_description: Option<String>,
    file_source_path: String,
    duplicate: Duplicate,
    creator_id: Option<Uuid>,
) -> Result<Uuid, crate::error::InsertFile> {
    use crate::error::InsertFile;
    use crate::inc_metric;
    use crate::storage::StorageHandler;
    use tracing::info;
    inc_metric!(conn, ins_file_attempts, 1);
    let file_name = path
        .file_name()
        .ok_or_else(|| InsertFile::Path(path.to_path_buf()))?
        .to_string_lossy()
        .to_string();
    if !path.exists() {
        return Err(InsertFile::Path(path.to_path_buf()));
    }
    let file_name = filename_override.unwrap_or(file_name);
    let created_on = chrono::Utc::now();
    let hash = StorageHandler::get_file_hash(path)?;
    let object_id = if let Duplicate::ForceUuid(object_id) = duplicate {
        object_id
    } else {
        Uuid::new_v4()
    };

    if let Some(file_info) = File::get_by_hash(conn, &hash).await? {
        let object_id = match duplicate {
            Duplicate::ReuseData | Duplicate::ForceUuid(_) => {
                info!("adding duplicate file record for {path:?}");
                inc_metric!(conn, ins_duplicate_reused_data, 1);
                let file = insert_new_file(
                    conn,
                    storage_root,
                    depth,
                    &file_name,
                    path,
                    &file_source_path,
                    created_on,
                    creator_id,
                )
                .await?;
                let object = Object {
                    object_id,
                    file_id: file.file_id,
                    object_description,
                    created_on,
                    creator_id,
                };
                Object::insert(conn, object).await?;
                Some(object_id)
            }
            Duplicate::ReuseObject => {
                info!("skipping duplicate record for {path:?}, reusing object");
                inc_metric!(conn, ins_duplicate_reused_object, 1);
                Object::get_by_hash(conn, &file_info.file_hash)
                    .await?
                    .map(|o| o.object_id)
            }
        };
        object_id.ok_or(InsertFile::ObjectMissing(hash))
    } else {
        let file = insert_new_file(
            conn,
            storage_root,
            depth,
            &file_name,
            path,
            &file_source_path,
            created_on,
            creator_id,
        )
        .await?;
        let object = Object {
            object_id,
            file_id: file.file_id,
            object_description,
            created_on,
            creator_id,
        };
        Object::insert(conn, object).await?;
        Ok(object_id)
    }
}

#[allow(clippy::too_many_arguments)]
#[tracing::instrument(skip(conn))]
pub async fn insert_new_file(
    conn: &mut sqlx::PgConnection,
    storage_root: &str,
    depth: u8,
    file_name: &str,
    path: &std::path::Path,
    file_source_path: &str,
    created_on: chrono::DateTime<chrono::Utc>,
    creator_id: Option<Uuid>,
) -> Result<File, crate::error::InsertFile> {
    use crate::inc_metric;
    use crate::storage::StorageHandler;
    use tracing::info;
    let file_uuid = Uuid::new_v4();
    let file_info =
        StorageHandler::write_file_to_uuid_folder(storage_root, depth, file_uuid, file_name, path)
            .await?;
    info!(
        "Wrote file {} to {}",
        file_info.dest_filename, file_info.dest_path
    );
    inc_metric!(conn, ins_new_file, 1);
    let file_record = File {
        file_id: file_uuid,
        file_hash: file_info.file_hash,
        file_filename: file_info.source_filename,
        file_source_path: file_source_path.to_string(),
        file_dest_path: file_info.dest_path,
        file_size: file_info.file_size,
        file_compressed_size: file_info.file_compressed_size,
        created_on,
        creator_id,
    };
    File::insert(conn, file_record)
        .await
        .map_err(crate::error::InsertFile::from)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duplicate {
    ReuseObject,
    ReuseData,
    ForceUuid(Uuid),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RDBWork {
    pub platform: String,
    pub name: String,
    pub serial: Option<String>,
    pub sha1: Option<String>,
    pub crc: Option<String>,
    pub md5: Option<String>,
    pub size: Option<i64>,
    pub description: Option<String>,
    pub releaseyear: Option<i32>,
    pub releasemonth: Option<i32>,
    pub releaseday: Option<i32>,
    pub genre: Option<String>,
    pub analog: Option<bool>,
    pub famitsu_rating: Option<i32>,
    pub franchise: Option<String>,
    pub publisher: Option<String>,
    pub rom_name: Option<String>,
    pub users: Option<i32>,
    pub esrb_rating: Option<String>,
    pub edge_issue: Option<i32>,
    pub rumble: Option<bool>,
    pub origin: Option<String>,
    pub enhancement_hw: Option<String>,
    pub elspa_rating: Option<String>,
    pub edge_rating: Option<i32>,
    pub region: Option<String>,
    pub developer: Option<String>,
}
impl RDBWork {
    pub async fn insert(conn: &mut PgConnection, model: RDBWork) -> Result<Self, Insert> {
        let record = sqlx::query_as!(
            Self,
            r#"
INSERT INTO rdb_work VALUES(
  $1, $2, $3, $4, $5, $6, $7, $8,
  $9, $10, $11, $12, $13, $14, $15,
  $16, $17, $18, $19, $20, $21, $22,
  $23, $24, $25, $26, $27
)
ON CONFLICT (platform, name) DO UPDATE SET
serial=EXCLUDED.serial,
sha1=EXCLUDED.sha1,
crc=EXCLUDED.crc,
md5=EXCLUDED.md5,
size=EXCLUDED.size,
description=EXCLUDED.description,
releaseyear=EXCLUDED.releaseyear,
releasemonth=EXCLUDED.releasemonth,
releaseday=EXCLUDED.releaseday,
genre=EXCLUDED.genre,
analog=EXCLUDED.analog,
famitsu_rating=EXCLUDED.famitsu_rating,
franchise=EXCLUDED.franchise,
publisher=EXCLUDED.publisher,
rom_name=EXCLUDED.rom_name,
users=EXCLUDED.users,
esrb_rating=EXCLUDED.esrb_rating,
edge_issue=EXCLUDED.edge_issue,
rumble=EXCLUDED.rumble,
origin=EXCLUDED.origin,
enhancement_hw=EXCLUDED.enhancement_hw,
elspa_rating=EXCLUDED.elspa_rating,
edge_rating=EXCLUDED.edge_rating,
region=EXCLUDED.region,
developer=EXCLUDED.developer
RETURNING *
"#,
            model.platform,
            model.name,
            model.serial,
            model.sha1,
            model.crc,
            model.md5,
            model.size,
            model.description,
            model.releaseyear,
            model.releasemonth,
            model.releaseday,
            model.genre,
            model.analog,
            model.famitsu_rating,
            model.franchise,
            model.publisher,
            model.rom_name,
            model.users,
            model.esrb_rating,
            model.edge_issue,
            model.rumble,
            model.origin,
            model.enhancement_hw,
            model.elspa_rating,
            model.edge_rating,
            model.region,
            model.developer,
        )
        .fetch_one(conn.as_mut())
        .await
        .map_err(|e| RecordSQL {
            table: Table::RDBWork,
            action: Action::Insert,
            source: e,
        })?;
        Ok(record)
    }
    pub async fn lookup(
        conn: &mut PgConnection,
        platform: &str,
        filename: &str,
        md5: Option<&str>,
    ) -> sqlx::Result<Option<Self>> {
        if let Some(md5) = md5 {
            sqlx::query_as!(
                Self,
                r#"
SELECT * FROM rdb_work
WHERE platform=$1 AND md5=$2
"#,
                platform,
                md5,
            )
            .fetch_optional(conn.as_mut())
            .await
        } else {
            sqlx::query_as!(
                Self,
                r#"
SELECT * FROM rdb_work
WHERE platform=$1 AND (name ILIKE $2 || '%' OR rom_name ILIKE $2|| '%')
"#,
                platform,
                filename
            )
            .fetch_optional(conn.as_mut())
            .await
        }
    }
}
