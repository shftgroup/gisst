use crate::{
    server::ServerState,
    utils::{check_header, get_metadata, parse_header},
};

use crate::error::ServerError;
use bytes::Bytes;
use gisst::inc_metric;
use gisst::models::File as GFile;
use uuid::Uuid;

use axum::{
    Extension,
    extract::Path,
    http::{StatusCode, header::HeaderMap},
    response::{IntoResponse, Response},
};

use gisst::storage::{FileInformation, PendingUpload, StorageHandler};
use std::collections::HashMap;
use std::sync::{RwLockReadGuard, RwLockWriteGuard};
trait ServerStateExt {
    fn get_pending_uploads(&'_ self) -> Option<RwLockReadGuard<'_, HashMap<Uuid, PendingUpload>>>;
    fn get_pending_uploads_mut(&'_ self) -> RwLockWriteGuard<'_, HashMap<Uuid, PendingUpload>>;
    fn insert_pending_upload(&self, uuid: Uuid, pending: PendingUpload) -> Option<PendingUpload>;
    fn remove_pending_upload(&self, uuid: Uuid) -> Option<PendingUpload>;
}
impl ServerStateExt for ServerState {
    fn get_pending_uploads(&'_ self) -> Option<RwLockReadGuard<'_, HashMap<Uuid, PendingUpload>>> {
        self.pending_uploads.read().ok()
    }

    fn get_pending_uploads_mut(&'_ self) -> RwLockWriteGuard<'_, HashMap<Uuid, PendingUpload>> {
        self.pending_uploads.write().unwrap_or_else(|mut e| {
            **e.get_mut() = std::collections::HashMap::new();
            self.pending_uploads.clear_poison();
            e.into_inner()
        })
    }

    fn insert_pending_upload(&self, uuid: Uuid, pending: PendingUpload) -> Option<PendingUpload> {
        let mut ups = self.get_pending_uploads_mut();
        ups.insert(uuid, pending)
    }

    fn remove_pending_upload(&self, uuid: Uuid) -> Option<PendingUpload> {
        let mut ups = self.get_pending_uploads_mut();
        ups.remove(&uuid)
    }
}

#[tracing::instrument(skip(app_state, auth), fields(userid))]
pub async fn head(
    app_state: Extension<ServerState>,
    headers: HeaderMap,
    auth: axum_login::AuthSession<crate::auth::AuthBackend>,
    Path(id): Path<Uuid>,
) -> Result<Response, ServerError> {
    tracing::Span::current().record(
        "userid",
        auth.user().await.as_ref().map(|u| u.creator_id.to_string()),
    );
    head_authenticated(&app_state, &headers, id).await
}
pub(crate) async fn head_authenticated(
    app_state: &ServerState,
    headers: &HeaderMap,
    id: Uuid,
) -> Result<Response, ServerError> {
    let tus_resumable: Option<String> = parse_header(headers, "Tus-Resumable");
    if tus_resumable.is_none() || tus_resumable.unwrap() != "1.0.0" {
        return Ok(([("Tus-Version", "1.0.0")], StatusCode::PRECONDITION_FAILED).into_response());
    }

    let mut conn = app_state.pool.acquire().await?;

    if let Some(file) = GFile::get_by_id(&mut conn, id).await? {
        return Ok(([
            ("Tus-Resumable", "1.0.0"),
            ("Upload-Offset", &file.file_size.to_string()),
            ("Cache-Control", "no-store"),
        ])
        .into_response());
    }

    if let Some((offset, length)) = app_state
        .get_pending_uploads()
        .and_then(|ups| ups.get(&id).map(|pu| (pu.offset, pu.length)))
    {
        Ok(([
            ("Tus-Resumable", "1.0.0"),
            ("Upload-Offset", &offset.to_string()),
            ("Upload-Length", &length.to_string()),
            ("Cache-Control", "no-store"),
        ])
        .into_response())
    } else {
        Ok((
            StatusCode::NOT_FOUND,
            format!("Unable to locate pending upload with id {id}"),
        )
            .into_response())
    }
}

fn is_octet_stream(val: &str) -> bool {
    val == "application/offset+octet-stream"
}

#[tracing::instrument(skip(app_state, body, auth), fields(userid))]
pub async fn patch(
    app_state: Extension<ServerState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    auth: axum_login::AuthSession<crate::auth::AuthBackend>,
    body: Bytes,
) -> Result<axum::response::Response, ServerError> {
    tracing::Span::current().record(
        "userid",
        auth.user().await.as_ref().map(|u| u.creator_id.to_string()),
    );
    let creator_id = auth
        .user()
        .await
        .ok_or(ServerError::AuthUserNotAuthenticated)?
        .creator_id;
    patch_authenticated(&app_state, &headers, id, body, Some(creator_id)).await
}
#[expect(clippy::too_many_lines)]
pub(crate) async fn patch_authenticated(
    app_state: &ServerState,
    headers: &HeaderMap,
    id: Uuid,
    body: Bytes,
    creator_id: Option<Uuid>,
) -> Result<axum::response::Response, ServerError> {
    if !check_header(headers, "Content-Type", is_octet_stream) {
        return Ok((StatusCode::UNSUPPORTED_MEDIA_TYPE, "Unknown content-type.").into_response());
    }
    let Some(offset): Option<usize> = parse_header(headers, "Upload-Offset") else {
        return Ok((StatusCode::UNSUPPORTED_MEDIA_TYPE, "No offset provided.").into_response());
    };

    // Check if file upload has completed, if so, send offset equal to length
    let mut conn = app_state.pool.acquire().await?;
    if let Some(f) = GFile::get_by_id(&mut conn, id).await? {
        return Ok((
            [
                ("Upload-Offset", f.file_size.to_string()),
                ("Cache-Control", "no-store".to_string()),
            ],
            StatusCode::NO_CONTENT,
        )
            .into_response());
    }

    // Check that file upload exists
    let Some((mut pu_offset, pu_length)) = app_state
        .get_pending_uploads()
        .and_then(|ups| ups.get(&id).map(|pu| (pu.offset, pu.length)))
    else {
        inc_metric!(conn, tus_patch_failed_missing, 1, id = id.to_string());
        return Err(ServerError::FileNotFound);
    };

    // Check that offset is correct
    if pu_offset != offset {
        inc_metric!(
            conn,
            tus_patch_failed_bad_offset,
            1,
            id = id.to_string(),
            pu_offset = pu_offset,
            offset = offset
        );
        return Ok((
            StatusCode::CONFLICT,
            format!("Client offset ({pu_offset}) does not match server offset ({offset})"),
        )
            .into_response());
    }

    // Check that length is not equal to offset (otherwise there are no bytes to write)
    if pu_offset >= pu_length {
        inc_metric!(
            conn,
            tus_patch_failed_offset_too_long,
            1,
            id = id.to_string(),
            pu_offset = pu_offset,
            pu_length = pu_length
        );
        return Ok((
            StatusCode::FORBIDDEN,
            "Upload-Offset is greater than or equal to Upload-Length.",
        )
            .into_response());
    }

    // Check that upload size is not greater than chunk size
    if body.len() > app_state.default_chunk_size {
        inc_metric!(
            conn,
            tus_patch_failed_upload_chunk_too_big,
            1,
            id = id.to_string(),
            len = body.len()
        );
        return Ok((
            StatusCode::FORBIDDEN,
            format!(
                "File is larger than maximum chunk size, ({}) > ({})",
                body.len(),
                app_state.default_chunk_size
            ),
        )
            .into_response());
    }

    // Append chunk to file
    let file_info = {
        let mut uploads = app_state.get_pending_uploads_mut();
        let Some(upload) = uploads.get_mut(&id) else {
            return Err(ServerError::FileNotFound);
        };
        upload.offset += body.len();
        pu_offset += body.len();
        upload.file_information.clone()
    };
    inc_metric!(
        conn,
        tus_patch_applied,
        1,
        id = id.to_string(),
        pu_offset = pu_offset,
        len = body.len()
    );

    StorageHandler::add_bytes_to_file(&app_state.temp_storage_path, &file_info, body.clone())
        .await?;

    // Check if upload is complete and clean up
    if pu_offset == pu_length {
        inc_metric!(conn, tus_completed, 1, file = file_info.dest_path);
        tracing::info!(
            "Got to rename file with the following, temp_path: {}, root_path:{}, file_info: {:?}",
            &app_state.temp_storage_path,
            &app_state.root_storage_path,
            &file_info
        );
        let gz_length = StorageHandler::rename_file_from_temp_to_storage(
            &app_state.root_storage_path,
            &app_state.temp_storage_path,
            &file_info,
        )
        .await?
        .and_then(|path| {
            std::fs::metadata(path)
                .ok()
                .and_then(|md| i64::try_from(md.len()).ok())
        });
        GFile::insert(
            &mut conn,
            GFile {
                file_id: id,
                file_hash: file_info.file_hash.clone(),
                file_filename: file_info.source_filename.clone(),
                file_source_path: file_info.source_path.clone(),
                file_dest_path: file_info.dest_path.clone(),
                file_size: i64::try_from(pu_length).map_err(ServerError::UploadTooBig)?,
                file_compressed_size: gz_length,
                created_on: chrono::Utc::now(),
                creator_id,
            },
        )
        .await?;
        let _ = app_state.remove_pending_upload(id);
    }

    Ok((
        [
            ("Upload-Offset", pu_offset.to_string()),
            ("Cache-Control", "no-store".to_string()),
        ],
        StatusCode::NO_CONTENT,
    )
        .into_response())
}

#[tracing::instrument(skip(app_state, auth), fields(userid))]
pub async fn creation(
    app_state: Extension<ServerState>,
    auth: axum_login::AuthSession<crate::auth::AuthBackend>,
    headers: HeaderMap,
) -> Result<Response, ServerError> {
    tracing::Span::current().record(
        "userid",
        auth.user().await.as_ref().map(|u| u.creator_id.to_string()),
    );
    let uuid = creation_authenticated(&app_state, &headers)
        .await
        .map_err(ServerError::from)?;
    // This unwrap is fine since the url is initialized on server start
    let base_url = crate::server::BASE_URL.get().unwrap();
    // Construct header response with id for resource/:id url
    Ok(creation_response(&format!("{base_url}/resources"), uuid))
}
pub(crate) async fn creation_authenticated(
    app_state: &ServerState,
    headers: &HeaderMap,
) -> Result<Uuid, crate::error::TUSCreate> {
    // Get file length header information
    // We are not allowing deferred length at this time
    let length: Option<usize> = parse_header(headers, "Upload-Length");

    if length.is_none() {
        return Err(crate::error::TUSCreate::MissingUploadLengthHeader);
    }

    let metadata = get_metadata(headers);

    let mut conn = app_state.pool.acquire().await?;

    // Upload-Metadata must supply a filename for the upload
    if metadata.is_none() {
        return Err(crate::error::TUSCreate::MissingUploadMetadataHeader);
    }

    let metadata = metadata.unwrap();
    for key in ["filename", "hash"] {
        if !metadata.contains_key(key) {
            return Err(crate::error::TUSCreate::MissingUploadMetadataHeaderValue(
                key.to_string(),
            ));
        }
    }

    // Initialize pending upload
    let new_uuid = Uuid::new_v4();
    let filename = metadata.get("filename").unwrap();
    let hash = metadata.get("hash").unwrap();
    let mut dest_path = StorageHandler::split_uuid_to_path_buf(new_uuid, app_state.folder_depth);
    dest_path.push(StorageHandler::get_dest_filename(hash, filename.as_str()));

    inc_metric!(
        conn,
        tus_create,
        1,
        length = length,
        filename = filename,
        hash = hash,
        dest_path = dest_path.to_str()
    );

    let file_info = FileInformation {
        source_filename: filename.clone(),
        source_path: String::new(),
        dest_filename: StorageHandler::get_dest_filename(hash, filename),
        dest_path: dest_path.to_string_lossy().to_string(),
        file_hash: hash.clone(),
        file_compressed_size: None,
        file_size: 0,
    };

    // Create temp file for PATCH
    StorageHandler::create_temp_file(&app_state.temp_storage_path, &file_info).await?;

    // Add pending upload to queue, ignore old one if present
    let _ = &app_state.insert_pending_upload(
        new_uuid,
        PendingUpload {
            file_information: file_info,
            length: length.unwrap(),
            offset: 0,
        },
    );
    Ok(new_uuid)
}
pub fn creation_response(path: &str, file: Uuid) -> Response {
    (
        [
            ("Tus-Resumable", "1.0.0"),
            ("Location", &format!("{path}/{file}")),
        ],
        StatusCode::CREATED,
    )
        .into_response()
}
