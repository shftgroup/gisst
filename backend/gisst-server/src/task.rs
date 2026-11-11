use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Connection;
use sqlx::postgres::PgConnection;
use std::{fmt, str::FromStr};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum TimeoutTaskError {
    #[error("duration conversion error {0:?}")]
    InvalidDuration(std::time::Duration),
    #[error("database error")]
    Sqlx(#[from] sqlx::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum CreateTaskError {
    #[error("create retroarch replay error")]
    CreateRetroArchReplayVideoError(#[from] CreateRetroArchReplayVideoError),
}

#[derive(Debug, thiserror::Error)]
pub enum TaskOutputError {
    #[error("can't append file ID {0:?} to output")]
    AppendFileFailed(Uuid),
    #[error("database error")]
    Sqlx(#[from] sqlx::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum CompleteTaskError {
    #[error("couldn't begin database transaction {0:?}")]
    BeginTransaction(sqlx::Error),
    #[error("couldn't commit database transaction {0:?}")]
    CommitTransaction(sqlx::Error),
    #[error("couldn't find task to complete {0:?}")]
    NoSuchTask(sqlx::Error),
    #[error("couldn't complete retroarch replay video generation task")]
    CreateRetroArchReplay(#[from] CreateRetroArchReplayVideoError),
}

#[derive(Debug, thiserror::Error)]
pub enum CreateRetroArchReplayVideoError {
    #[error("database error")]
    Sqlx(#[from] sqlx::Error),
    #[error("not a replay start")]
    NotReplay,
    #[error("not a retroarch replay")]
    NotRetroArch,
    #[error("Video exists already")]
    AlreadyCreated,
    #[error("No uploaded video file")]
    NoUploadedFile,
    #[error("No replay associated with task")]
    NoReplay,
    #[error("No search indexer available")]
    NoIndexer,
    #[error("Couldn't insert record")]
    Insert(#[from] gisst::error::Insert),
    #[error("couldn't de/serialize embeddata or task output")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[sqlx(rename_all = "lowercase", type_name = "task_state")]
#[serde(rename_all = "lowercase")]
pub enum TaskState {
    Idle,
    Active,
    Error,
    Cancel,
    Done,
}

impl FromStr for TaskState {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "idle" => Ok(TaskState::Idle),
            "active" => Ok(TaskState::Active),
            "error" => Ok(TaskState::Error),
            "cancel" => Ok(TaskState::Cancel),
            "done" => Ok(TaskState::Done),
            _ => Err("Unrecognized TaskState enum value"),
        }
    }
}

impl fmt::Display for TaskState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Idle => write!(f, "idle"),
            Self::Active => write!(f, "active"),
            Self::Error => write!(f, "error"),
            Self::Cancel => write!(f, "cancel"),
            Self::Done => write!(f, "done"),
        }
    }
}

#[expect(clippy::struct_field_names, reason = "Has to match database columns")]
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Task {
    pub task_id: Uuid,
    pub task_created_on: DateTime<Utc>,
    pub task_retry_count: i32,
    pub task_type: String,
    pub task_claimant: Option<String>, // a task runner ID
    pub task_claimed_on: Option<DateTime<Utc>>,
    pub task_updated_on: DateTime<Utc>,
    pub task_state: TaskState,
    pub task_status: sqlx::types::JsonValue,
    pub task_last_status: Option<sqlx::types::JsonValue>,
    pub task_input: sqlx::types::JsonValue,
    pub task_output: sqlx::types::JsonValue,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct OutputFiles {
    files: Vec<Uuid>,
}

const TASK_RETRY_LIMIT: i32 = 5;

const TASK_RA_VIDEO: &str = "retroarch_replay_video";

impl Task {
    pub async fn get_by_id(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Self>> {
        sqlx::query_as!(
            Self,
            r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                      task_claimant, task_claimed_on, task_updated_on,
                      task_state as "task_state:_",
                      task_status, task_last_status, task_input, task_output
               FROM task WHERE task_id = $1
            "#,
            id
        )
        .fetch_optional(conn)
        .await
    }
    pub async fn get_tasks(
        conn: &mut PgConnection,
        task_state: Option<TaskState>,
        task_type: Option<&str>,
    ) -> sqlx::Result<Vec<Self>> {
        match (task_state, task_type) {
            (Some(state), Some(ttype)) => {
                sqlx::query_as!(
                    Self,
                    r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                              task_claimant, task_claimed_on, task_updated_on,
                              task_state as "task_state:_",
                              task_status, task_last_status, task_input, task_output
                       FROM task
                       WHERE task_state = $1 AND task_type = $2"#,
                    state as _,
                    ttype
                )
                .fetch_all(conn)
                .await
            }
            (None, Some(ttype)) => {
                sqlx::query_as!(
                    Self,
                    r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                              task_claimant, task_claimed_on, task_updated_on,
                              task_state as "task_state:_",
                              task_status, task_last_status, task_input, task_output
                       FROM task
                       WHERE task_type = $1"#,
                    ttype
                )
                .fetch_all(conn)
                .await
            }
            (Some(state), None) => {
                sqlx::query_as!(
                    Self,
                    r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                              task_claimant, task_claimed_on, task_updated_on,
                              task_state as "task_state:_",
                              task_status, task_last_status, task_input, task_output
                       FROM task
                       WHERE task_state = $1"#,
                    state as _
                )
                .fetch_all(conn)
                .await
            }
            (None, None) => {
                sqlx::query_as!(
                    Self,
                    r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                              task_claimant, task_claimed_on, task_updated_on,
                              task_state as "task_state:_",
                              task_status, task_last_status, task_input, task_output
                       FROM task"#
                )
                .fetch_all(conn)
                .await
            }
        }
    }
    pub async fn claim_available(
        conn: &mut PgConnection,
        task_type: Option<&str>,
        claimant_id: &str,
    ) -> sqlx::Result<Option<Self>> {
        let mut tx = conn.begin().await?;
        let task = if let Some(task_type) = task_type {
            sqlx::query_as!(
                Self,
                r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                          task_claimant, task_claimed_on, task_updated_on,
                          task_state as "task_state:_", task_status, task_last_status, task_input, task_output
                   FROM task
                   WHERE task_type = $1 AND
                     (task_state = 'idle' OR
                      (task_state = 'error' AND task_retry_count < $2))"#,
                task_type, TASK_RETRY_LIMIT
            )
                .fetch_optional(tx.as_mut())
                .await?
        } else {
            sqlx::query_as!(
                Self,
                r#"SELECT task_id, task_created_on, task_retry_count, task_type,
                          task_claimant, task_claimed_on, task_updated_on,
                          task_state as "task_state:_", task_status, task_last_status, task_input, task_output
                   FROM task
                   WHERE task_state = 'idle' OR
                     (task_state = 'error' AND task_retry_count < $1)"#,
                TASK_RETRY_LIMIT
            )
                .fetch_optional(tx.as_mut())
                .await?
        }.map(|t| Task{
            task_claimant: Some(claimant_id.to_string()),
            task_claimed_on: Some(Utc::now()),
            task_updated_on: Utc::now(),
            task_state: TaskState::Active,
            task_retry_count: t.task_retry_count+1,
            ..t
        });
        if let Some(task) = task {
            sqlx::query!(
                r#"UPDATE task
                   SET task_state='active', task_retry_count=$2,
                       task_claimant=$3, task_claimed_on=$4, task_updated_on=$5
                   WHERE task_id=$1"#,
                task.task_id,
                task.task_retry_count,
                task.task_claimant,
                task.task_claimed_on,
                task.task_updated_on
            )
            .execute(tx.as_mut())
            .await?;
            tx.commit().await?;
            Ok(Some(task))
        } else {
            Ok(None)
        }
    }
    pub async fn update_status(
        conn: &mut PgConnection,
        id: Uuid,
        status: sqlx::types::JsonValue,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r#"UPDATE task
               SET task_last_status=task_status, task_status=$2, task_updated_on=current_timestamp
               WHERE task_id=$1"#,
            id,
            status
        )
        .execute(conn)
        .await
        .map(|_qr| ())
    }
    pub async fn complete(
        conn: &mut PgConnection,
        task_id: Uuid,
        result: sqlx::types::JsonValue,
        indexer: Option<&gisst::search::MeiliIndexer>,
    ) -> Result<(), CompleteTaskError> {
        let mut tx = conn
            .begin()
            .await
            .map_err(CompleteTaskError::BeginTransaction)?;
        let task = sqlx::query_as!(
            Self,
            r#"UPDATE task
               SET task_last_status=task_status, task_status=$2, task_updated_on=current_timestamp, task_state='done'
               WHERE task_id=$1
               RETURNING task_id, task_created_on, task_retry_count,
                  task_type, task_claimant, task_claimed_on, task_updated_on,
                  task_state as "task_state:_",
                  task_status, task_last_status, task_input, task_output"#,
            task_id,
            result
        )
        .fetch_one(tx.as_mut())
        .await
        .map_err(CompleteTaskError::NoSuchTask)?;
        // Only one task type for now
        #[expect(clippy::single_match)]
        match task.task_type.as_str() {
            TASK_RA_VIDEO => {
                let indexer = indexer.ok_or(CreateRetroArchReplayVideoError::NoIndexer)?;
                Self::complete_retroarch_video_task(tx.as_mut(), &task, indexer).await?;
            }
            _ => {}
        }
        tx.commit()
            .await
            .map_err(CompleteTaskError::CommitTransaction)?;
        Ok(())
    }
    async fn complete_retroarch_video_task(
        conn: &mut PgConnection,
        task: &Task,
        indexer: &gisst::search::MeiliIndexer,
    ) -> Result<(), CreateRetroArchReplayVideoError> {
        use gisst::models::{File, Replay, Video};
        use server_types::embed::{EmbedDataInfo, PlayerStartTemplateInfo};
        let input: EmbedDataInfo = serde_json::from_value(task.task_input.clone())?;
        let output: OutputFiles = serde_json::from_value(task.task_output.clone())?;
        let file_id = *output
            .files
            .first()
            .ok_or(CreateRetroArchReplayVideoError::NoUploadedFile)?;
        File::get_by_id(conn, file_id)
            .await?
            .ok_or(CreateRetroArchReplayVideoError::NoUploadedFile)?;
        let video_id = Uuid::new_v4();
        let replay_id = match input.start {
            PlayerStartTemplateInfo::Replay(replay) => replay.replay_id,
            _ => {
                return Err(CreateRetroArchReplayVideoError::NoReplay);
            }
        };
        Video::insert(
            conn,
            Video {
                video_id,
                file_id,
                creator_id: Uuid::nil(),
                created_on: chrono::Utc::now(),
            },
        )
        .await?;
        Replay::attach_video(conn, replay_id, video_id, indexer).await?;
        Ok(())
    }
    pub async fn error(
        conn: &mut PgConnection,
        task_id: Uuid,
        status: sqlx::types::JsonValue,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r#"UPDATE task
               SET task_last_status=task_status, task_status=$2, task_updated_on=current_timestamp, task_state='error'
               WHERE task_id=$1"#,
            task_id,
            status
        )
        .execute(conn)
        .await
        .map(|_qr| ())
    }
    pub async fn timeout_stale(
        conn: &mut PgConnection,
        interval: std::time::Duration,
    ) -> Result<Vec<Self>, TimeoutTaskError> {
        sqlx::query_as!(
            Self,
            r#"UPDATE task
               SET task_updated_on=current_timestamp,task_state='error',
                   task_last_status=task_status,
                   task_status=jsonb_set('{"reason":"timeout","status":{}}'::jsonb, '{status}', task_status)
               WHERE current_timestamp - task_updated_on > $1
               RETURNING task_id, task_created_on, task_retry_count,
                  task_type, task_claimant, task_claimed_on, task_updated_on,
                  task_state as "task_state:_",
                  task_status, task_last_status, task_input, task_output"#,
            sqlx::postgres::types::PgInterval::try_from(interval).map_err(|_e| TimeoutTaskError::InvalidDuration(interval))?,
        ).fetch_all(conn).await.map_err(TimeoutTaskError::Sqlx)
    }
    /// Create (if needed) or return the pending replay video task for this replay.
    pub async fn create_retroarch_replay_video(
        conn: &mut PgConnection,
        embed_data: &server_types::embed::EmbedDataInfo,
    ) -> Result<Self, CreateRetroArchReplayVideoError> {
        use serde_json::json;
        use server_types::embed::PlayerStartTemplateInfo;
        let PlayerStartTemplateInfo::Replay(replay) = &embed_data.start else {
            return Err(CreateRetroArchReplayVideoError::NotReplay);
        };
        if embed_data.environment.environment_framework != gisst::model_enums::Framework::RetroArch
        {
            return Err(CreateRetroArchReplayVideoError::NotRetroArch);
        }
        if replay.video_id.is_some() {
            return Err(CreateRetroArchReplayVideoError::AlreadyCreated);
        }
        if let Some(task) = sqlx::query_as!(
            Self,
            r#"
SELECT task_id, task_created_on, task_retry_count, task_type,
       task_claimant, task_claimed_on, task_updated_on,
       task_state as "task_state:_", task_status,
       task_last_status, task_input, task_output
FROM task
WHERE task_type = $1
      AND task_state != 'done'
      AND (task_input #>> '{start,data,replay_id}')::uuid = $2"#,
            TASK_RA_VIDEO,
            replay.replay_id,
        )
        .fetch_optional(conn.as_mut())
        .await?
        {
            return Ok(task);
        }
        let task = Task {
            task_id: Uuid::new_v4(),
            task_created_on: Utc::now(),
            task_retry_count: 0,
            task_type: TASK_RA_VIDEO.to_string(),
            task_claimant: None,
            task_claimed_on: None,
            task_updated_on: Utc::now(),
            task_state: TaskState::Idle,
            task_status: json!({}),
            task_last_status: None,
            task_input: serde_json::to_value(embed_data)?,
            task_output: json!({"files":[]}),
        };
        let task = sqlx::query_as!(
            Self,
            r#"INSERT INTO task
               VALUES($1, $2, $3, $4, $5, $6, current_timestamp, $7, $8, $9, $10, $11)
               RETURNING task_id, task_created_on, task_retry_count,
                  task_type, task_claimant, task_claimed_on, task_updated_on,
                  task_state as "task_state:_",
                  task_status, task_last_status, task_input, task_output"#,
            task.task_id,
            task.task_created_on,
            task.task_retry_count,
            task.task_type,
            task.task_claimant,
            task.task_claimed_on,
            task.task_state as _,
            task.task_status,
            task.task_last_status,
            task.task_input,
            task.task_output,
        )
        .fetch_one(conn)
        .await?;
        Ok(task)
    }
    fn file_limit(&self) -> Option<usize> {
        if self.task_type == TASK_RA_VIDEO {
            Some(1)
        } else {
            None
        }
    }
    pub async fn append_file(
        &mut self,
        conn: &mut PgConnection,
        file_id: Uuid,
    ) -> Result<(), TaskOutputError> {
        let file_limit = self.file_limit();
        let files = self
            .task_output
            .as_object_mut()
            .and_then(|o| o.get_mut("files"))
            .and_then(|fs| fs.as_array_mut())
            .ok_or(TaskOutputError::AppendFileFailed(file_id))?;
        if file_limit.is_some_and(|l| files.len() >= l) {
            return Err(TaskOutputError::AppendFileFailed(file_id));
        }
        files.push(serde_json::json!(file_id));
        self.task_updated_on = sqlx::query!(
            r#"UPDATE task SET task_updated_on=current_timestamp, task_output=$2 WHERE task_id=$1 RETURNING task_updated_on"#,
            self.task_id,
            self.task_output,
        ).fetch_one(conn).await.map_err(TaskOutputError::from)?.task_updated_on;
        Ok(())
    }
    pub fn has_file(&self, file: Uuid) -> bool {
        let Ok(file_str) = serde_json::to_value(file) else {
            return false;
        };
        self.task_output
            .as_object()
            .and_then(|o| o.get("files"))
            .and_then(|fs| fs.as_array())
            .is_some_and(|fs| fs.contains(&file_str))
    }
}
#[cfg(test)]
impl Task {
    pub async fn create_conntest(conn: &mut PgConnection) -> sqlx::Result<Self> {
        use serde_json::json;
        let task = Task {
            task_id: Uuid::new_v4(),
            task_created_on: Utc::now(),
            task_retry_count: 0,
            task_type: "conntest".to_string(),
            task_claimant: None,
            task_claimed_on: None,
            task_updated_on: Utc::now(),
            task_state: TaskState::Idle,
            task_status: json!({}),
            task_last_status: None,
            task_input: json!({"example":0}),
            task_output: json!({}),
        };
        sqlx::query_as!(
            Self,
            r#"INSERT INTO task
               VALUES($1, $2, $3, $4, $5, $6, current_timestamp, $7, $8, $9, $10, $11)
               RETURNING task_id, task_created_on, task_retry_count,
                  task_type, task_claimant, task_claimed_on, task_updated_on,
                  task_state as "task_state:_",
                  task_status, task_last_status, task_input, task_output"#,
            task.task_id,
            task.task_created_on,
            task.task_retry_count,
            task.task_type,
            task.task_claimant,
            task.task_claimed_on,
            task.task_state as _,
            task.task_status,
            task.task_last_status,
            task.task_input,
            task.task_output,
        )
        .fetch_one(conn)
        .await
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sqlx::postgres::PgPool;
    #[sqlx::test(migrations = "../migrations/")]
    async fn sorting_filtering(pool: PgPool) -> sqlx::Result<()> {
        let mut conn = pool.acquire().await?;
        let uuid_1 = Uuid::new_v4();
        let uuid_2 = Uuid::new_v4();
        let uuid_3 = Uuid::new_v4();
        let uuid_4 = Uuid::new_v4();
        let uuid_5 = Uuid::new_v4();
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp, 10, 'a', 'runner1', null, current_timestamp,'error','{"reason":"unknown", "progress":0.5}'::jsonb, '{"example":0}'::jsonb, '{}'::jsonb)"#, uuid_1).execute(conn.as_mut()).await?;
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp, 1, 'a', null, null, current_timestamp, 'error', '{}'::jsonb, '{"example":0}'::jsonb, '{}'::jsonb)"#, uuid_2).execute(conn.as_mut()).await?;
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp, 1, 'a', null, null, current_timestamp, 'done', '{"progress":1.0}'::jsonb, '{"example":0}'::jsonb, '{"example":0}'::jsonb)"#, uuid_3).execute(conn.as_mut()).await?;
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp, 1, 'b', null, null, current_timestamp, 'idle', '{}'::jsonb, '{"example":2}'::jsonb, '{}'::jsonb)"#, uuid_4).execute(conn.as_mut()).await?;
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp, 1, 'b', null, null, current_timestamp, 'error', '{}'::jsonb, '{"example":0}'::jsonb, '{}'::jsonb)"#, uuid_5).execute(conn.as_mut()).await?;
        assert_eq!(Task::get_tasks(conn.as_mut(), None, None).await?.len(), 5);
        assert_eq!(
            Task::get_tasks(conn.as_mut(), Some(TaskState::Done), None)
                .await?
                .len(),
            1
        );
        assert_eq!(
            Task::get_tasks(conn.as_mut(), None, Some("b")).await?.len(),
            2
        );
        assert_eq!(
            Task::get_tasks(conn.as_mut(), Some(TaskState::Error), Some("a"))
                .await?
                .len(),
            2
        );
        let a_claim = Task::claim_available(conn.as_mut(), Some("a"), "test")
            .await?
            .unwrap();
        assert_eq!(a_claim.task_id, uuid_2);
        Ok(())
    }
    #[sqlx::test(migrations = "../migrations/")]
    async fn updating(pool: PgPool) -> sqlx::Result<()> {
        let mut conn = pool.acquire().await?;
        let task = Task::create_conntest(conn.as_mut()).await?;
        let conntest_claim = Task::claim_available(conn.as_mut(), Some("conntest"), "test")
            .await?
            .unwrap();
        assert_eq!(
            Task::claim_available(conn.as_mut(), Some("conntest"), "test").await?,
            None
        );
        assert_eq!(task.task_id, conntest_claim.task_id);
        assert_eq!(
            Task::get_by_id(conn.as_mut(), conntest_claim.task_id)
                .await?
                .unwrap()
                .task_state,
            TaskState::Active
        );
        Task::update_status(conn.as_mut(), conntest_claim.task_id, json!({"changed":1})).await?;
        assert_eq!(
            Task::get_by_id(conn.as_mut(), conntest_claim.task_id)
                .await?
                .unwrap()
                .task_status,
            json!({"changed":1})
        );
        Task::complete(
            conn.as_mut(),
            conntest_claim.task_id,
            json!({"finished":1}),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            Task::get_by_id(conn.as_mut(), conntest_claim.task_id)
                .await?
                .unwrap()
                .task_state,
            TaskState::Done
        );
        assert_eq!(
            Task::claim_available(conn.as_mut(), Some("conntest"), "test").await?,
            None
        );
        let task = Task::create_conntest(conn.as_mut()).await?;
        for i in 0..TASK_RETRY_LIMIT {
            let conntest_claim = Task::claim_available(conn.as_mut(), Some("conntest"), "test")
                .await?
                .unwrap();
            Task::error(conn.as_mut(), conntest_claim.task_id, json!({"attempt":i})).await?;
            assert_eq!(
                Task::get_by_id(conn.as_mut(), task.task_id)
                    .await?
                    .unwrap()
                    .task_state,
                TaskState::Error
            );
        }
        assert_eq!(
            Task::claim_available(conn.as_mut(), Some("conntest"), "test").await?,
            None
        );
        Ok(())
    }
    #[sqlx::test(migrations = "../migrations/")]
    async fn timeout_stale(pool: PgPool) -> sqlx::Result<()> {
        let mut conn = pool.acquire().await?;
        let t1id = Uuid::new_v4();
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp - interval '02:00.00', 1, 'a', 'test1', current_timestamp - interval '01:00.00', current_timestamp - interval '01:00.00', 'active', '{}'::jsonb, '{"example":2}'::jsonb, '{}'::jsonb)"#, t1id).execute(conn.as_mut()).await?;
        sqlx::query!(r#"INSERT INTO task VALUES (gen_random_uuid(), current_timestamp - interval '00:10.00', 1, 'a', 'test2', current_timestamp - interval '00:01.00', current_timestamp - interval '00:01.00', 'active', '{}'::jsonb, '{"example":2}'::jsonb, '{}'::jsonb)"#).execute(conn.as_mut()).await?;
        let cancelled = Task::timeout_stale(conn.as_mut(), std::time::Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(cancelled.len(), 1);
        assert_eq!(cancelled[0].task_id, t1id);
        assert_eq!(cancelled[0].task_state, TaskState::Error);
        Ok(())
    }
    #[sqlx::test(migrations = "../migrations/")]
    async fn not_cancelled(pool: PgPool) -> sqlx::Result<()> {
        let mut conn = pool.acquire().await?;
        let t1id = Uuid::new_v4();
        sqlx::query!(r#"INSERT INTO task VALUES ($1, current_timestamp - interval '00:20.00', 1, 'a', 'test1', current_timestamp - interval '00:01.00', current_timestamp - interval '00:01.00', 'active', '{}'::jsonb, '{"example":2}'::jsonb, '{}'::jsonb)"#, t1id).execute(conn.as_mut()).await?;
        sqlx::query!(r#"INSERT INTO task VALUES (gen_random_uuid(), current_timestamp - interval '00:10.00', 1, 'a', 'test2', current_timestamp - interval '00:01.00', current_timestamp - interval '00:01.00', 'active', '{}'::jsonb, '{"example":2}'::jsonb, '{}'::jsonb)"#).execute(conn.as_mut()).await?;
        let cancelled = Task::timeout_stale(conn.as_mut(), std::time::Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(cancelled.len(), 0);
        Ok(())
    }
}
