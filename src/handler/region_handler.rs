use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::{model::{DistrictModel, ProvinceModel, RegionModel}, schema::FilterOptions, AppState};

#[derive(Deserialize)]
pub struct RegionFilterOptions {
    region: Option<i32>,
}

#[derive(Deserialize)]
pub struct DistrictFilterOptions {
    region: Option<i32>,
    province: Option<i32>,
}

pub async fn region_list_handler(
    State(data): State<Arc<AppState>>,
    Path((from, limit)): Path<(i32, i32)>,
    Query(_opts): Query<FilterOptions>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let offset = from;
    let base_query =
        r#"SELECT id_dpto, codigo_dpto, nombre_dpto, abreviatura_dpto FROM drt_departamento"#;
    let mut query_builder = sqlx::QueryBuilder::new(base_query);
    if limit > 0 {
        query_builder.push(" LIMIT ? OFFSET ?");
    }
    let mut query = query_builder.build_query_as::<RegionModel>();
    if limit > 0 {
        query = query.bind(limit);
        query = query.bind(offset);
    }
    let notes: Vec<RegionModel> = query.fetch_all(&data.db).await.map_err(|e| {
        let error_response = serde_json::json!({
            "status": "error2",
            "message": format!("Database error: {}", e),
        });
        (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
    })?;
    if limit == 0 {
        return Ok(Json(serde_json::json!(notes)));
    }
    let total_count: i64 = sqlx::query_scalar(r#"SELECT COUNT(*) FROM drt_departamento"#)
        .fetch_one(&data.db)
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format!("Database error: {}", e),
            });
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;

    let note_responses: Vec<RegionModel> = notes.into_iter().collect();
    let json_response = serde_json::json!({
        "size": total_count,
        "data": note_responses
    });
    Ok(Json(json_response))
}

pub async fn province_list_handler(
    Path((from, limit)): Path<(i32, i32)>,
    Query(opts): Query<RegionFilterOptions>,
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let offset = from;
    let base_query =
        r#"SELECT id_pais, id_dpto, id_prov, nombre_prov, abreviatura_prov, codigo_prov, government_id FROM drt_provincia WHERE 1 = 1"#;
    let mut query_builder = sqlx::QueryBuilder::new(base_query);
    if let Some(region) = opts.region {
        query_builder.push(" AND id_dpto = ").push_bind(region);
    }
    if limit > 0 {
        query_builder.push(" LIMIT ? OFFSET ?");
    }
    let mut query = query_builder.build_query_as::<ProvinceModel>();
    if limit > 0 {
        query = query.bind(limit);
        query = query.bind(offset);
    }
    let notes: Vec<ProvinceModel> = query.fetch_all(&data.db).await.map_err(|e| {
        let error_response = serde_json::json!({
            "status": "error2",
            "message": format!("Database error: {}", e),
        });
        (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
    })?;
    if limit == 0 {
        return Ok(Json(serde_json::json!(notes)));
    }
    let mut count_query_builder =
        sqlx::QueryBuilder::new(r#"SELECT COUNT(*) FROM drt_provincia WHERE 1 = 1"#);
    if let Some(region) = opts.region {
        count_query_builder
            .push(" AND id_dpto = ")
            .push_bind(region);
    }
    let total_count: i64 = count_query_builder
        .build_query_scalar()
        .fetch_one(&data.db)
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format!("Database error: {}", e),
            });
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;
    let note_responses: Vec<ProvinceModel> = notes.into_iter().collect();
    let json_response = serde_json::json!({
        "size": total_count,
        "data": note_responses
    });
    Ok(Json(json_response))
}

pub async fn district_list_handler(
    Path((from, limit)): Path<(i32, i32)>,
    Query(opts): Query<DistrictFilterOptions>,
    State(data): State<Arc<AppState>>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let offset = from;
    let base_query =
        r#"SELECT id_pais, id_dpto, id_prov, id_distrito, nombre_dist, abreviatura_dist, id_ubg, codigo_dist FROM drt_distrito WHERE 1 = 1"#;
    let mut query_builder = sqlx::QueryBuilder::new(base_query);
    if let Some(region) = opts.region {
        query_builder.push(" AND id_dpto = ").push_bind(region);
    }
    if let Some(province) = opts.province {
        query_builder.push(" AND id_prov = ").push_bind(province);
    }
    if limit > 0 {
        query_builder.push(" LIMIT ? OFFSET ?");
    }
    let mut query = query_builder.build_query_as::<DistrictModel>();
    if limit > 0 {
        query = query.bind(limit);
        query = query.bind(offset);
    }
    let notes: Vec<DistrictModel> = query.fetch_all(&data.db).await.map_err(|e| {
        let error_response = serde_json::json!({
            "status": "error2",
            "message": format!("Database error: {}", e),
        });
        (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
    })?;
    if limit == 0 {
        return Ok(Json(serde_json::json!(notes)));
    }
    let mut count_query_builder =
        sqlx::QueryBuilder::new(r#"SELECT COUNT(*) FROM drt_distrito WHERE 1 = 1"#);
    if let Some(region) = opts.region {
        count_query_builder
            .push(" AND id_dpto = ")
            .push_bind(region);
    }
    if let Some(province) = opts.province {
        count_query_builder
            .push(" AND id_prov = ")
            .push_bind(province);
    }
    let total_count: i64 = count_query_builder
        .build_query_scalar()
        .fetch_one(&data.db)
        .await
        .map_err(|e| {
            let error_response = serde_json::json!({
                "status": "error",
                "message": format!("Database error: {}", e),
            });
            (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
        })?;
    let note_responses: Vec<DistrictModel> = notes.into_iter().collect();
    let json_response = serde_json::json!({
        "size": total_count,
        "data": note_responses
    });
    Ok(Json(json_response))
}