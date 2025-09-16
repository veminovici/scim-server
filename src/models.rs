use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// SCIM Resource - Base trait for all SCIM resources
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScimResource {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "externalId")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    pub schemas: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub resource_type: String,
    pub created: DateTime<Utc>,
    pub last_modified: DateTime<Utc>,
    pub location: String,
    pub version: String,
}

/// SCIM User Resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    #[serde(flatten)]
    pub resource: ScimResource,
    
    // Core attributes
    #[serde(rename = "userName")]
    pub user_name: String,
    pub name: Option<Name>,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(rename = "nickName")]
    pub nick_name: Option<String>,
    #[serde(rename = "profileUrl")]
    pub profile_url: Option<String>,
    pub title: Option<String>,
    #[serde(rename = "userType")]
    pub user_type: Option<String>,
    #[serde(rename = "preferredLanguage")]
    pub preferred_language: Option<String>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub active: Option<bool>,
    pub password: Option<String>,
    
    // Contact information
    pub emails: Option<Vec<Email>>,
    #[serde(rename = "phoneNumbers")]
    pub phone_numbers: Option<Vec<PhoneNumber>>,
    pub ims: Option<Vec<Im>>,
    pub photos: Option<Vec<Photo>>,
    pub addresses: Option<Vec<Address>>,
    
    // Enterprise attributes
    pub enterprise: Option<EnterpriseUser>,
    
    // Custom attributes
    #[serde(flatten)]
    pub custom_attributes: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Name {
    pub formatted: Option<String>,
    pub family_name: Option<String>,
    pub given_name: Option<String>,
    pub middle_name: Option<String>,
    pub honorific_prefix: Option<String>,
    pub honorific_suffix: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email {
    pub value: String,
    pub display: Option<String>,
    #[serde(rename = "type")]
    pub email_type: Option<String>,
    pub primary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoneNumber {
    pub value: String,
    pub display: Option<String>,
    #[serde(rename = "type")]
    pub phone_type: Option<String>,
    pub primary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Im {
    pub value: String,
    pub display: Option<String>,
    #[serde(rename = "type")]
    pub im_type: Option<String>,
    pub primary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    pub value: String,
    pub display: Option<String>,
    #[serde(rename = "type")]
    pub photo_type: Option<String>,
    pub primary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub formatted: Option<String>,
    pub street_address: Option<String>,
    pub locality: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    #[serde(rename = "type")]
    pub address_type: Option<String>,
    pub primary: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseUser {
    pub employee_number: Option<String>,
    pub cost_center: Option<String>,
    pub organization: Option<String>,
    pub division: Option<String>,
    pub department: Option<String>,
    pub manager: Option<Manager>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manager {
    pub value: Option<String>,
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    pub display_name: Option<String>,
}

/// SCIM Group Resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    #[serde(flatten)]
    pub resource: ScimResource,
    
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub members: Option<Vec<Member>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Member {
    pub value: String,
    #[serde(rename = "$ref")]
    pub reference: Option<String>,
    pub display: Option<String>,
    #[serde(rename = "type")]
    pub member_type: Option<String>,
}

/// SCIM Schema Resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    #[serde(flatten)]
    pub resource: ScimResource,
    
    pub name: String,
    pub description: Option<String>,
    pub attributes: Vec<Attribute>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attribute {
    pub name: String,
    #[serde(rename = "type")]
    pub attribute_type: String,
    pub multi_valued: bool,
    pub description: Option<String>,
    pub required: bool,
    pub case_exact: Option<bool>,
    pub mutability: Option<String>,
    pub returned: Option<String>,
    pub uniqueness: Option<String>,
    pub reference_types: Option<Vec<String>>,
    pub sub_attributes: Option<Vec<Attribute>>,
}

/// SCIM ResourceType Resource
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceType {
    #[serde(flatten)]
    pub resource: ScimResource,
    
    pub name: String,
    pub description: Option<String>,
    pub endpoint: String,
    pub schema: String,
    pub schema_extensions: Option<Vec<SchemaExtension>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaExtension {
    pub schema: String,
    pub required: bool,
}

/// SCIM List Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResponse<T> {
    pub total_results: i32,
    pub items_per_page: i32,
    pub start_index: i32,
    pub schemas: Vec<String>,
    pub resources: Option<Vec<T>>,
}

/// SCIM Error Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub schemas: Vec<String>,
    pub detail: String,
    pub status: String,
    pub scim_type: Option<String>,
}

/// SCIM Patch Operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchRequest {
    pub schemas: Vec<String>,
    pub operations: Vec<PatchOperation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchOperation {
    pub op: String, // "add", "remove", "replace"
    pub path: Option<String>,
    pub value: Option<serde_json::Value>,
}

/// SCIM Search Request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub schemas: Vec<String>,
    pub attributes: Option<Vec<String>>,
    pub excluded_attributes: Option<Vec<String>>,
    pub filter: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>,
    pub start_index: Option<i32>,
    pub count: Option<i32>,
}

impl User {
    pub fn new(user_name: String) -> Self {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        
        Self {
            resource: ScimResource {
                id: Some(id.clone()),
                external_id: None,
                meta: Some(Meta {
                    resource_type: "User".to_string(),
                    created: now,
                    last_modified: now,
                    location: format!("/Users/{}", id),
                    version: "W/\"1\"".to_string(),
                }),
                schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:User".to_string()],
            },
            user_name,
            name: None,
            display_name: None,
            nick_name: None,
            profile_url: None,
            title: None,
            user_type: None,
            preferred_language: None,
            locale: None,
            timezone: None,
            active: Some(true),
            password: None,
            emails: None,
            phone_numbers: None,
            ims: None,
            photos: None,
            addresses: None,
            enterprise: None,
            custom_attributes: HashMap::new(),
        }
    }
}

impl Group {
    pub fn new(display_name: String) -> Self {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        
        Self {
            resource: ScimResource {
                id: Some(id.clone()),
                external_id: None,
                meta: Some(Meta {
                    resource_type: "Group".to_string(),
                    created: now,
                    last_modified: now,
                    location: format!("/Groups/{}", id),
                    version: "W/\"1\"".to_string(),
                }),
                schemas: vec!["urn:ietf:params:scim:schemas:core:2.0:Group".to_string()],
            },
            display_name,
            members: None,
        }
    }
}
