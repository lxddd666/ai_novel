use serde_json::Value;

pub fn get_string(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(|v| v.as_str().map(String::from))
}

pub fn get_array(value: &Value, key: &str) -> Option<Vec<Value>> {
    value.get(key).and_then(|v| v.as_array().cloned())
}

pub fn get_i64(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(|v| v.as_i64())
}
