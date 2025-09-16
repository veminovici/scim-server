use crate::models::*;
use crate::service::ScimService;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
};
use serde_json::{json, Value};
use std::sync::Arc;

/// State shared across all handlers
pub type AppState = axum::extract::State<Arc<ScimService>>;

/// Query parameters for list operations
#[derive(Debug, serde::Deserialize)]
pub struct ListQuery {
    pub start_index: Option<i32>,
    pub count: Option<i32>,
    pub filter: Option<String>,
    pub attributes: Option<String>,
    pub excluded_attributes: Option<String>,
}

impl Default for ListQuery {
    fn default() -> Self {
        Self {
            start_index: Some(1),
            count: Some(100),
            filter: None,
            attributes: None,
            excluded_attributes: None,
        }
    }
}

/// User handlers
pub async fn create_user(
    State(service): State<Arc<ScimService>>,
    Json(user): Json<User>,
) -> Result<(StatusCode, Json<User>), (StatusCode, Json<ErrorResponse>)> {
    match service.create_user(user).await {
        Ok(created_user) => Ok((StatusCode::CREATED, Json(created_user))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn get_user(
    State(service): State<Arc<ScimService>>,
    Path(id): Path<String>,
) -> Result<Json<User>, (StatusCode, Json<ErrorResponse>)> {
    match service.get_user(&id).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: "User not found".to_string(),
                status: "404".to_string(),
                scim_type: Some("uniqueness".to_string()),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn update_user(
    State(service): State<Arc<ScimService>>,
    Path(id): Path<String>,
    Json(user): Json<User>,
) -> Result<Json<User>, (StatusCode, Json<ErrorResponse>)> {
    match service.update_user(&id, user).await {
        Ok(Some(updated_user)) => Ok(Json(updated_user)),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: "User not found".to_string(),
                status: "404".to_string(),
                scim_type: Some("uniqueness".to_string()),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn delete_user(
    State(service): State<Arc<ScimService>>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    match service.delete_user(&id).await {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: "User not found".to_string(),
                status: "404".to_string(),
                scim_type: Some("uniqueness".to_string()),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn list_users(
    State(service): State<Arc<ScimService>>,
    Query(params): Query<ListQuery>,
) -> Result<Json<ListResponse<User>>, (StatusCode, Json<ErrorResponse>)> {
    let start_index = params.start_index.unwrap_or(1);
    let count = params.count.unwrap_or(100);
    
    match service.search_users(params.filter.as_deref(), start_index, count).await {
        Ok(users) => {
            let total_results = users.len() as i32;
            Ok(Json(ListResponse {
                total_results,
                items_per_page: count,
                start_index,
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
                resources: Some(users),
            }))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn search_users(
    State(service): State<Arc<ScimService>>,
    Json(search_request): Json<SearchRequest>,
) -> Result<Json<ListResponse<User>>, (StatusCode, Json<ErrorResponse>)> {
    let start_index = search_request.start_index.unwrap_or(1);
    let count = search_request.count.unwrap_or(100);
    
    match service.search_users(search_request.filter.as_deref(), start_index, count).await {
        Ok(users) => {
            let total_results = users.len() as i32;
            Ok(Json(ListResponse {
                total_results,
                items_per_page: count,
                start_index,
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
                resources: Some(users),
            }))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

/// Group handlers
pub async fn create_group(
    State(service): State<Arc<ScimService>>,
    Json(group): Json<Group>,
) -> Result<(StatusCode, Json<Group>), (StatusCode, Json<ErrorResponse>)> {
    match service.create_group(group).await {
        Ok(created_group) => Ok((StatusCode::CREATED, Json(created_group))),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn get_group(
    State(service): State<Arc<ScimService>>,
    Path(id): Path<String>,
) -> Result<Json<Group>, (StatusCode, Json<ErrorResponse>)> {
    match service.get_group(&id).await {
        Ok(Some(group)) => Ok(Json(group)),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: "Group not found".to_string(),
                status: "404".to_string(),
                scim_type: Some("uniqueness".to_string()),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn update_group(
    State(service): State<Arc<ScimService>>,
    Path(id): Path<String>,
    Json(group): Json<Group>,
) -> Result<Json<Group>, (StatusCode, Json<ErrorResponse>)> {
    match service.update_group(&id, group).await {
        Ok(Some(updated_group)) => Ok(Json(updated_group)),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: "Group not found".to_string(),
                status: "404".to_string(),
                scim_type: Some("uniqueness".to_string()),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn delete_group(
    State(service): State<Arc<ScimService>>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    match service.delete_group(&id).await {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: "Group not found".to_string(),
                status: "404".to_string(),
                scim_type: Some("uniqueness".to_string()),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn list_groups(
    State(service): State<Arc<ScimService>>,
    Query(params): Query<ListQuery>,
) -> Result<Json<ListResponse<Group>>, (StatusCode, Json<ErrorResponse>)> {
    let start_index = params.start_index.unwrap_or(1);
    let count = params.count.unwrap_or(100);
    
    match service.search_groups(params.filter.as_deref(), start_index, count).await {
        Ok(groups) => {
            let total_results = groups.len() as i32;
            Ok(Json(ListResponse {
                total_results,
                items_per_page: count,
                start_index,
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
                resources: Some(groups),
            }))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

pub async fn search_groups(
    State(service): State<Arc<ScimService>>,
    Json(search_request): Json<SearchRequest>,
) -> Result<Json<ListResponse<Group>>, (StatusCode, Json<ErrorResponse>)> {
    let start_index = search_request.start_index.unwrap_or(1);
    let count = search_request.count.unwrap_or(100);
    
    match service.search_groups(search_request.filter.as_deref(), start_index, count).await {
        Ok(groups) => {
            let total_results = groups.len() as i32;
            Ok(Json(ListResponse {
                total_results,
                items_per_page: count,
                start_index,
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
                resources: Some(groups),
            }))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                schemas: vec!["urn:ietf:params:scim:api:messages:2.0:Error".to_string()],
                detail: e.to_string(),
                status: "500".to_string(),
                scim_type: None,
            }),
        )),
    }
}

/// Schema handlers
pub async fn get_schemas() -> Result<Json<ListResponse<Schema>>, (StatusCode, Json<ErrorResponse>)> {
    let user_schema = Schema {
        resource: ScimResource {
            id: Some("urn:ietf:params:scim:schemas:core:2.0:User".to_string()),
            external_id: None,
            meta: Some(Meta {
                resource_type: "Schema".to_string(),
                created: chrono::Utc::now(),
                last_modified: chrono::Utc::now(),
                location: "/Schemas/urn:ietf:params:scim:schemas:core:2.0:User".to_string(),
                version: "W/\"1\"".to_string(),
            }),
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:Schema".to_string()],
        },
        name: "User".to_string(),
        description: Some("User Account".to_string()),
        attributes: vec![
            Attribute {
                name: "userName".to_string(),
                attribute_type: "string".to_string(),
                multi_valued: false,
                description: Some("Unique identifier for the User".to_string()),
                required: true,
                case_exact: Some(false),
                mutability: Some("readWrite".to_string()),
                returned: Some("default".to_string()),
                uniqueness: Some("server".to_string()),
                reference_types: None,
                sub_attributes: None,
            },
            Attribute {
                name: "name".to_string(),
                attribute_type: "complex".to_string(),
                multi_valued: false,
                description: Some("The components of the user's real name".to_string()),
                required: false,
                case_exact: Some(false),
                mutability: Some("readWrite".to_string()),
                returned: Some("default".to_string()),
                uniqueness: None,
                reference_types: None,
                sub_attributes: Some(vec![
                    Attribute {
                        name: "formatted".to_string(),
                        attribute_type: "string".to_string(),
                        multi_valued: false,
                        description: Some("The full name".to_string()),
                        required: false,
                        case_exact: Some(false),
                        mutability: Some("readWrite".to_string()),
                        returned: Some("default".to_string()),
                        uniqueness: None,
                        reference_types: None,
                        sub_attributes: None,
                    },
                ]),
            },
            Attribute {
                name: "active".to_string(),
                attribute_type: "boolean".to_string(),
                multi_valued: false,
                description: Some("A Boolean value indicating the User's administrative status".to_string()),
                required: false,
                case_exact: None,
                mutability: Some("readWrite".to_string()),
                returned: Some("default".to_string()),
                uniqueness: None,
                reference_types: None,
                sub_attributes: None,
            },
        ],
    };
    
    let group_schema = Schema {
        resource: ScimResource {
            id: Some("urn:ietf:params:scim:schemas:core:2.0:Group".to_string()),
            external_id: None,
            meta: Some(Meta {
                resource_type: "Schema".to_string(),
                created: chrono::Utc::now(),
                last_modified: chrono::Utc::now(),
                location: "/Schemas/urn:ietf:params:scim:schemas:core:2.0:Group".to_string(),
                version: "W/\"1\"".to_string(),
            }),
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:Schema".to_string()],
        },
        name: "Group".to_string(),
        description: Some("Group".to_string()),
        attributes: vec![
            Attribute {
                name: "displayName".to_string(),
                attribute_type: "string".to_string(),
                multi_valued: false,
                description: Some("A human-readable name for the Group".to_string()),
                required: true,
                case_exact: Some(false),
                mutability: Some("readWrite".to_string()),
                returned: Some("default".to_string()),
                uniqueness: Some("none".to_string()),
                reference_types: None,
                sub_attributes: None,
            },
            Attribute {
                name: "members".to_string(),
                attribute_type: "complex".to_string(),
                multi_valued: true,
                description: Some("A list of members of the Group".to_string()),
                required: false,
                case_exact: None,
                mutability: Some("readWrite".to_string()),
                returned: Some("default".to_string()),
                uniqueness: None,
                reference_types: None,
                sub_attributes: Some(vec![
                    Attribute {
                        name: "value".to_string(),
                        attribute_type: "string".to_string(),
                        multi_valued: false,
                        description: Some("Identifier of the member of this Group".to_string()),
                        required: false,
                        case_exact: Some(false),
                        mutability: Some("immutable".to_string()),
                        returned: Some("default".to_string()),
                        uniqueness: None,
                        reference_types: None,
                        sub_attributes: None,
                    },
                ]),
            },
        ],
    };
    
    Ok(Json(ListResponse {
        total_results: 2,
        items_per_page: 100,
        start_index: 1,
        schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
        resources: Some(vec![user_schema, group_schema]),
    }))
}

pub async fn get_resource_types() -> Result<Json<ListResponse<ResourceType>>, (StatusCode, Json<ErrorResponse>)> {
    let user_resource_type = ResourceType {
        resource: ScimResource {
            id: Some("User".to_string()),
            external_id: None,
            meta: Some(Meta {
                resource_type: "ResourceType".to_string(),
                created: chrono::Utc::now(),
                last_modified: chrono::Utc::now(),
                location: "/ResourceTypes/User".to_string(),
                version: "W/\"1\"".to_string(),
            }),
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:ResourceType".to_string()],
        },
        name: "User".to_string(),
        description: Some("User Account".to_string()),
        endpoint: "/Users".to_string(),
        schema: "urn:ietf:params:scim:schemas:core:2.0:User".to_string(),
        schema_extensions: None,
    };
    
    let group_resource_type = ResourceType {
        resource: ScimResource {
            id: Some("Group".to_string()),
            external_id: None,
            meta: Some(Meta {
                resource_type: "ResourceType".to_string(),
                created: chrono::Utc::now(),
                last_modified: chrono::Utc::now(),
                location: "/ResourceTypes/Group".to_string(),
                version: "W/\"1\"".to_string(),
            }),
            schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:ResourceType".to_string()],
        },
        name: "Group".to_string(),
        description: Some("Group".to_string()),
        endpoint: "/Groups".to_string(),
        schema: "urn:ietf:params:scim:schemas:core:2.0:Group".to_string(),
        schema_extensions: None,
    };
    
    Ok(Json(ListResponse {
        total_results: 2,
        items_per_page: 100,
        start_index: 1,
        schemas: vec!["urn:ietf:params:scim:api:messages:2.0:ListResponse".to_string()],
        resources: Some(vec![user_resource_type, group_resource_type]),
    }))
}

/// Service provider configuration
pub async fn get_service_provider_config() -> Result<Json<Value>, (StatusCode, Json<ErrorResponse>)> {
    let config = json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:ServiceProviderConfig"],
        "patch": {
            "supported": true
        },
        "bulk": {
            "supported": false,
            "maxOperations": 0,
            "maxPayloadSize": 0
        },
        "filter": {
            "supported": true,
            "maxResults": 200
        },
        "changePassword": {
            "supported": false
        },
        "sort": {
            "supported": false
        },
        "etag": {
            "supported": true
        },
        "authenticationSchemes": [
            {
                "name": "OAuth Bearer Token",
                "description": "Authentication scheme using the OAuth Bearer Token Standard",
                "specUri": "http://www.rfc-editor.org/info/rfc6750",
                "type": "oauthbearertoken",
                "primary": true
            }
        ],
        "meta": {
            "location": "/ServiceProviderConfig",
            "resourceType": "ServiceProviderConfig",
            "created": chrono::Utc::now().to_rfc3339(),
            "lastModified": chrono::Utc::now().to_rfc3339(),
            "version": "W/\"1\""
        }
    });
    
    Ok(Json(config))
}
