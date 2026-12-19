use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub data: ModData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModData {
    pub id: String,
    pub game_scoped_id: String,
    pub game_id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub adult_content: bool,
    pub uploader: UserInfo,
    pub category: Category,
    pub stats: Stats,
    pub tags: Vec<Tag>,
    pub status: String,
    pub primary_image: ImageInfo,
    pub gallery_images: Vec<GalleryImage>,
    pub main_file_version: MainFileVersion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub downloads: u64,
    pub unique_downloads: u64,
    pub views: u64,
    pub endorsements: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageInfo {
    pub url: String,
    pub thumbnail_url: String,
    pub large_thumbnail_url: String,
    pub blurred_thumbnail_url: String,
    pub blurred_large_thumbnail_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryImage {
    pub url: String,
    pub thumbnail_url: String,
    pub large_thumbnail_url: String,
    pub blurred_thumbnail_url: String,
    pub blurred_large_thumbnail_url: String,
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MainFileVersion {
    pub id: String,
    pub game_scoped_id: String,
    pub is_primary: bool,
    pub supports_mod_managers: bool,
    pub count: u64,
}
