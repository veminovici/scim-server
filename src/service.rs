use crate::models::*;
use anyhow::Result;
use async_trait::async_trait;
use dashmap::DashMap;
use std::sync::Arc;
use uuid::Uuid;

/// Trait for SCIM resource storage operations
#[async_trait]
pub trait ScimStorage<T> {
    async fn create(&self, resource: T) -> Result<T>;
    async fn get_by_id(&self, id: &str) -> Result<Option<T>>;
    async fn get_by_external_id(&self, external_id: &str) -> Result<Option<T>>;
    async fn update(&self, id: &str, resource: T) -> Result<Option<T>>;
    async fn delete(&self, id: &str) -> Result<bool>;
    async fn list(&self, start_index: i32, count: i32) -> Result<Vec<T>>;
    async fn search(&self, filter: Option<&str>, start_index: i32, count: i32) -> Result<Vec<T>>;
}

/// In-memory storage implementation for demo purposes
pub struct InMemoryStorage<T> {
    data: Arc<DashMap<String, T>>,
    external_id_index: Arc<DashMap<String, String>>, // external_id -> id mapping
}

impl<T> InMemoryStorage<T> {
    pub fn new() -> Self {
        Self {
            data: Arc::new(DashMap::new()),
            external_id_index: Arc::new(DashMap::new()),
        }
    }
}

impl<T> Default for InMemoryStorage<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Generic implementation removed to avoid conflicts with specific implementations

impl<T> InMemoryStorage<T> {
    // Generic methods removed to avoid conflicts with specialized implementations
}

/// Specialized implementations for User and Group
pub type UserStorage = InMemoryStorage<User>;
pub type GroupStorage = InMemoryStorage<Group>;

impl UserStorage {
    fn get_scim_resource<'a>(&self, user: &'a User) -> Option<&'a ScimResource> {
        Some(&user.resource)
    }
    
    fn get_scim_resource_mut<'a>(&self, user: &'a mut User) -> Option<&'a mut ScimResource> {
        Some(&mut user.resource)
    }
    
    async fn apply_filter(&self, users: Vec<User>, filter: &str) -> Result<Vec<User>> {
        // Simple filter implementation for users
        if filter.contains("userName") {
            let user_name = extract_filter_value(filter, "userName");
            if let Some(user_name) = user_name {
                return Ok(users.into_iter()
                    .filter(|u| u.user_name.contains(&user_name))
                    .collect());
            }
        }
        
        if filter.contains("active") {
            let active = extract_filter_value(filter, "active");
            if let Some(active_str) = active {
                let active_bool = active_str.parse::<bool>().unwrap_or(true);
                return Ok(users.into_iter()
                    .filter(|u| u.active.unwrap_or(true) == active_bool)
                    .collect());
            }
        }
        
        Ok(users)
    }
}

#[async_trait]
impl ScimStorage<User> for UserStorage {
    async fn create(&self, mut user: User) -> Result<User> {
        let id = Uuid::new_v4().to_string();
        
        // Update the user with the new ID
        user.resource.id = Some(id.clone());
        let now = chrono::Utc::now();
        user.resource.meta = Some(Meta {
            resource_type: "User".to_string(),
            created: now,
            last_modified: now,
            location: format!("/Users/{}", id),
            version: "W/\"1\"".to_string(),
        });
        
        // Index external_id if present
        if let Some(external_id) = &user.resource.external_id {
            self.external_id_index.insert(external_id.clone(), id.clone());
        }
        
        self.data.insert(id, user.clone());
        Ok(user)
    }

    async fn get_by_id(&self, id: &str) -> Result<Option<User>> {
        Ok(self.data.get(id).map(|entry| entry.value().clone()))
    }

    async fn get_by_external_id(&self, external_id: &str) -> Result<Option<User>> {
        if let Some(id) = self.external_id_index.get(external_id) {
            self.get_by_id(&id).await
        } else {
            Ok(None)
        }
    }

    async fn update(&self, id: &str, mut user: User) -> Result<Option<User>> {
        if let Some(mut entry) = self.data.get_mut(id) {
            // Update metadata
            user.resource.id = Some(id.to_string());
            if let Some(meta) = &mut user.resource.meta {
                meta.last_modified = chrono::Utc::now();
                meta.version = format!("W/\"{}\"", 
                    chrono::Utc::now().timestamp());
            }
            
            *entry = user.clone();
            Ok(Some(user))
        } else {
            Ok(None)
        }
    }

    async fn delete(&self, id: &str) -> Result<bool> {
        if let Some((_, user)) = self.data.remove(id) {
            // Remove from external_id index if present
            if let Some(external_id) = &user.resource.external_id {
                self.external_id_index.remove(external_id);
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn list(&self, start_index: i32, count: i32) -> Result<Vec<User>> {
        let start = (start_index - 1).max(0) as usize;
        
        let mut results: Vec<User> = self.data
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        
        results.sort_by_key(|user| user.resource.id.clone().unwrap_or_default());
        
        Ok(results.into_iter().skip(start).take(count as usize).collect())
    }

    async fn search(&self, filter: Option<&str>, start_index: i32, count: i32) -> Result<Vec<User>> {
        let mut results = self.list(start_index, count).await?;
        
        if let Some(filter_str) = filter {
            results = self.apply_filter(results, filter_str).await?;
        }
        
        Ok(results)
    }
}

impl GroupStorage {
    fn get_scim_resource<'a>(&self, group: &'a Group) -> Option<&'a ScimResource> {
        Some(&group.resource)
    }
    
    fn get_scim_resource_mut<'a>(&self, group: &'a mut Group) -> Option<&'a mut ScimResource> {
        Some(&mut group.resource)
    }
    
    async fn apply_filter(&self, groups: Vec<Group>, filter: &str) -> Result<Vec<Group>> {
        // Simple filter implementation for groups
        if filter.contains("displayName") {
            let display_name = extract_filter_value(filter, "displayName");
            if let Some(display_name) = display_name {
                return Ok(groups.into_iter()
                    .filter(|g| g.display_name.contains(&display_name))
                    .collect());
            }
        }
        
        Ok(groups)
    }
}

#[async_trait]
impl ScimStorage<Group> for GroupStorage {
    async fn create(&self, mut group: Group) -> Result<Group> {
        let id = Uuid::new_v4().to_string();
        
        // Update the group with the new ID
        group.resource.id = Some(id.clone());
        let now = chrono::Utc::now();
        group.resource.meta = Some(Meta {
            resource_type: "Group".to_string(),
            created: now,
            last_modified: now,
            location: format!("/Groups/{}", id),
            version: "W/\"1\"".to_string(),
        });
        
        // Index external_id if present
        if let Some(external_id) = &group.resource.external_id {
            self.external_id_index.insert(external_id.clone(), id.clone());
        }
        
        self.data.insert(id, group.clone());
        Ok(group)
    }

    async fn get_by_id(&self, id: &str) -> Result<Option<Group>> {
        Ok(self.data.get(id).map(|entry| entry.value().clone()))
    }

    async fn get_by_external_id(&self, external_id: &str) -> Result<Option<Group>> {
        if let Some(id) = self.external_id_index.get(external_id) {
            self.get_by_id(&id).await
        } else {
            Ok(None)
        }
    }

    async fn update(&self, id: &str, mut group: Group) -> Result<Option<Group>> {
        if let Some(mut entry) = self.data.get_mut(id) {
            // Update metadata
            group.resource.id = Some(id.to_string());
            if let Some(meta) = &mut group.resource.meta {
                meta.last_modified = chrono::Utc::now();
                meta.version = format!("W/\"{}\"", 
                    chrono::Utc::now().timestamp());
            }
            
            *entry = group.clone();
            Ok(Some(group))
        } else {
            Ok(None)
        }
    }

    async fn delete(&self, id: &str) -> Result<bool> {
        if let Some((_, group)) = self.data.remove(id) {
            // Remove from external_id index if present
            if let Some(external_id) = &group.resource.external_id {
                self.external_id_index.remove(external_id);
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }

    async fn list(&self, start_index: i32, count: i32) -> Result<Vec<Group>> {
        let start = (start_index - 1).max(0) as usize;
        
        let mut results: Vec<Group> = self.data
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        
        results.sort_by_key(|group| group.resource.id.clone().unwrap_or_default());
        
        Ok(results.into_iter().skip(start).take(count as usize).collect())
    }

    async fn search(&self, filter: Option<&str>, start_index: i32, count: i32) -> Result<Vec<Group>> {
        let mut results = self.list(start_index, count).await?;
        
        if let Some(filter_str) = filter {
            results = self.apply_filter(results, filter_str).await?;
        }
        
        Ok(results)
    }
}

fn extract_filter_value(filter: &str, attribute: &str) -> Option<String> {
    // Simple regex to extract values from SCIM filters
    // This is a basic implementation - a real system would use a proper SCIM filter parser
    let pattern = format!(r#"{} eq "([^"]+)""#, attribute);
    let re = regex::Regex::new(&pattern).ok()?;
    let captures = re.captures(filter)?;
    captures.get(1).map(|m| m.as_str().to_string())
}

/// SCIM Service layer
pub struct ScimService {
    pub user_storage: UserStorage,
    pub group_storage: GroupStorage,
}

impl ScimService {
    pub fn new() -> Self {
        Self {
            user_storage: UserStorage::new(),
            group_storage: GroupStorage::new(),
        }
    }
    
    pub async fn create_user(&self, user: User) -> Result<User> {
        self.user_storage.create(user).await
    }
    
    pub async fn get_user(&self, id: &str) -> Result<Option<User>> {
        self.user_storage.get_by_id(id).await
    }
    
    pub async fn get_user_by_external_id(&self, external_id: &str) -> Result<Option<User>> {
        self.user_storage.get_by_external_id(external_id).await
    }
    
    pub async fn update_user(&self, id: &str, user: User) -> Result<Option<User>> {
        self.user_storage.update(id, user).await
    }
    
    pub async fn delete_user(&self, id: &str) -> Result<bool> {
        self.user_storage.delete(id).await
    }
    
    pub async fn list_users(&self, start_index: i32, count: i32) -> Result<Vec<User>> {
        self.user_storage.list(start_index, count).await
    }
    
    pub async fn search_users(&self, filter: Option<&str>, start_index: i32, count: i32) -> Result<Vec<User>> {
        self.user_storage.search(filter, start_index, count).await
    }
    
    pub async fn create_group(&self, group: Group) -> Result<Group> {
        self.group_storage.create(group).await
    }
    
    pub async fn get_group(&self, id: &str) -> Result<Option<Group>> {
        self.group_storage.get_by_id(id).await
    }
    
    pub async fn get_group_by_external_id(&self, external_id: &str) -> Result<Option<Group>> {
        self.group_storage.get_by_external_id(external_id).await
    }
    
    pub async fn update_group(&self, id: &str, group: Group) -> Result<Option<Group>> {
        self.group_storage.update(id, group).await
    }
    
    pub async fn delete_group(&self, id: &str) -> Result<bool> {
        self.group_storage.delete(id).await
    }
    
    pub async fn list_groups(&self, start_index: i32, count: i32) -> Result<Vec<Group>> {
        self.group_storage.list(start_index, count).await
    }
    
    pub async fn search_groups(&self, filter: Option<&str>, start_index: i32, count: i32) -> Result<Vec<Group>> {
        self.group_storage.search(filter, start_index, count).await
    }
}

impl Default for ScimService {
    fn default() -> Self {
        Self::new()
    }
}
