mod index;
mod posts;
mod channels;
mod published_posts;
mod published_posts_retry;
mod media;
mod templates;

use axum::routing::{get, post};
use axum::{Router, middleware, extract::Extension};
use crate::http::middleware::require_auth;
use crate::http::state::AppState;
use self::index::index;
use self::posts::{
    posts_index, post_new, post_create, post_edit, post_update, post_delete,
    bulk_delete_posts_handler, bulk_update_status_handler, bulk_schedule_posts_handler,
};
use self::channels::{
    channels_index, channel_new, channel_create, channel_edit, channel_update, channel_delete,
};
use self::published_posts::{published_posts_index, published_posts_stats};
use self::published_posts_retry::retry_published_post;
use self::media::{media_index, media_upload, media_delete, media_update, media_list_json};
use self::templates::{
    templates_index, template_new, template_create,
    template_edit, template_update, template_delete, template_use,
};

pub fn admin_routes(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/posts", get(index)) // Alias for consistency
        .route("/posts/manage", get(posts_index))
        .route("/posts/new", get(post_new).post(post_create))
        .route("/posts/:id/edit", get(post_edit).post(post_update))
        .route("/posts/:id/delete", post(post_delete))
        .route("/posts/bulk/delete", post(bulk_delete_posts_handler))
        .route("/posts/bulk/status", post(bulk_update_status_handler))
        .route("/posts/bulk/schedule", post(bulk_schedule_posts_handler))
        .route("/channels/manage", get(channels_index))
        .route("/channels/new", get(channel_new).post(channel_create))
        .route("/channels/:id/edit", get(channel_edit).post(channel_update))
        .route("/channels/:id/delete", post(channel_delete))
        .route("/published", get(published_posts_index))
        .route("/published/stats", get(published_posts_stats))
        .route("/published/:id/retry", post(retry_published_post))
        .route("/media", get(media_index).post(media_upload))
        .route("/media/api/list", get(media_list_json))
        .route("/media/:id/delete", post(media_delete))
        .route("/media/:id/update", post(media_update))
        .route("/templates", get(templates_index))
        .route("/templates/new", get(template_new).post(template_create))
        .route("/templates/:id/edit", get(template_edit).post(template_update))
        .route("/templates/:id/delete", post(template_delete))
        .route("/templates/:id/use", post(template_use))
        // Keep Extension layers for backward compatibility during migration
        .layer(Extension(state.pool.clone()))
        .layer(Extension(state.storage.clone()))
        // Store AppState in extensions for HandlerContext to access
        .layer(Extension(state))
        .layer(middleware::from_fn(require_auth))
}

