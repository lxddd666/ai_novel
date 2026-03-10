use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct GeneratedContent {
    pub content: String,
    pub outline: GeneratedOutline,
    pub characters_mentioned: Vec<CharacterMention>,
    pub items_obtained: Vec<ItemObtained>,
    pub plot_holes: Vec<PlotHole>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeneratedOutline {
    pub title: String,
    pub summary: String,
    pub plot_points: Vec<String>,
    pub turning_point: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMention {
    pub id: i64,
    pub action: String,
    pub growth: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemObtained {
    pub name: String,
    pub way: String,
    pub chapter: i32,
    pub holder: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlotHole {
    pub title: String,
    pub description: String,
}

pub fn generate_outline_prompt(
    chapter_number: i32,
    title: &str,
    previous_outline: Option<&str>,
) -> String {
    format!(
        r#"Generate an outline for chapter {} of a novel with the title "{}".

Previous chapter outline:
{}

Please generate a JSON response with the following structure:
{{
    "title": "Chapter title",
    "summary": "Brief summary of what happens in this chapter",
    "plot_points": ["point 1", "point 2", "point 3"],
    "turning_point": "The main twist or turning point in this chapter"
}}

Respond with only valid JSON."#,
        chapter_number,
        title,
        previous_outline.unwrap_or("No previous outline")
    )
}

pub fn generate_content_prompt(
    chapter_number: i32,
    title: &str,
    outline: &str,
    characters: &str,
    items: &str,
) -> String {
    format!(
        r#"Write chapter {} titled "{}" based on the following outline:

{}

Characters involved: {}
Items: {}

Please generate a JSON response with the following structure:
{{
    "content": "The full chapter content in novel style...",
    "characters_mentioned": [
        {{"id": 1, "action": "What the character did", "growth": "How they changed"}}
    ],
    "items_obtained": [
        {{"name": "item name", "way": "how obtained", "chapter": {}, "holder": "who has it"}}
    ],
    "plot_holes": [
        {{"title": "Plot hole title", "description": "Description of the unresolved plot point"}}
    ]
}}

Write in novel style with descriptive narrative. Respond with only valid JSON."#,
        chapter_number,
        title,
        outline,
        characters,
        items,
        chapter_number
    )
}

pub fn parse_generated_content(response: &str) -> Result<GeneratedContent, serde_json::Error> {
    serde_json::from_str(response)
}
