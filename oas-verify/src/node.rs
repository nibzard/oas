//! Internal node representation with location preservation

use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// Location information in the source document
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Location {
    /// Line number (1-based, 0 if unknown)
    pub line: usize,
    /// Column number (1-based, 0 if unknown)
    pub column: usize,
    /// JSON Pointer to this node
    pub json_pointer: String,
    /// Byte offset in source (if available)
    pub byte_offset: Option<usize>,
}

impl Location {
    pub fn unknown() -> Self {
        Self {
            line: 0,
            column: 0,
            json_pointer: String::new(),
            byte_offset: None,
        }
    }

    pub fn new(line: usize, column: usize, json_pointer: String) -> Self {
        Self {
            line,
            column,
            json_pointer,
            byte_offset: None,
        }
    }

    pub fn with_offset(mut self, offset: usize) -> Self {
        self.byte_offset = Some(offset);
        self
    }
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.line == 0 && self.column == 0 {
            write!(f, "{}", self.json_pointer)
        } else if self.json_pointer.is_empty() {
            write!(f, "line {}, column {}", self.line, self.column)
        } else {
            write!(f, "line {}, column {} ({})", self.line, self.column, self.json_pointer)
        }
    }
}

/// Internal node type that preserves structure and location information
#[derive(Debug, Clone)]
pub enum Node {
    /// Null value
    Null { location: Location },
    /// Boolean value
    Bool { value: bool, location: Location },
    /// Number value (stored as string to preserve precision)
    Number { value: String, location: Location },
    /// String value
    String { value: String, location: Location },
    /// Array of nodes
    Array { items: Vec<Node>, location: Location },
    /// Object/map (key → node)
    Object { fields: HashMap<String, Node>, location: Location },
}

impl Node {
    /// Get the location of this node
    pub fn location(&self) -> &Location {
        match self {
            Node::Null { location } => location,
            Node::Bool { location, .. } => location,
            Node::Number { location, .. } => location,
            Node::String { location, .. } => location,
            Node::Array { location, .. } => location,
            Node::Object { location, .. } => location,
        }
    }

    /// Get the location as mutable
    pub fn location_mut(&mut self) -> &mut Location {
        match self {
            Node::Null { location } => location,
            Node::Bool { location, .. } => location,
            Node::Number { location, .. } => location,
            Node::String { location, .. } => location,
            Node::Array { location, .. } => location,
            Node::Object { location, .. } => location,
        }
    }

    /// Check if node is null
    pub fn is_null(&self) -> bool {
        matches!(self, Node::Null { .. })
    }

    /// Check if node is a boolean
    pub fn is_bool(&self) -> bool {
        matches!(self, Node::Bool { .. })
    }

    /// Check if node is a number
    pub fn is_number(&self) -> bool {
        matches!(self, Node::Number { .. })
    }

    /// Check if node is a string
    pub fn is_string(&self) -> bool {
        matches!(self, Node::String { .. })
    }

    /// Check if node is an array
    pub fn is_array(&self) -> bool {
        matches!(self, Node::Array { .. })
    }

    /// Check if node is an object
    pub fn is_object(&self) -> bool {
        matches!(self, Node::Object { .. })
    }

    /// Get as boolean if applicable
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Node::Bool { value, .. } => Some(*value),
            _ => None,
        }
    }

    /// Get as string if applicable (also works for numbers)
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Node::String { value, .. } => Some(value),
            Node::Number { value, .. } => Some(value),
            _ => None,
        }
    }

    /// Get as array if applicable
    pub fn as_array(&self) -> Option<&[Node]> {
        match self {
            Node::Array { items, .. } => Some(items),
            _ => None,
        }
    }

    /// Get as object if applicable
    pub fn as_object(&self) -> Option<&HashMap<String, Node>> {
        match self {
            Node::Object { fields, .. } => Some(fields),
            _ => None,
        }
    }

    /// Get a field from an object
    pub fn get(&self, key: &str) -> Option<&Node> {
        match self {
            Node::Object { fields, .. } => fields.get(key),
            _ => None,
        }
    }

    /// Convert from serde_json::Value (for compatibility)
    pub fn from_json(value: Value, location: Location) -> Self {
        match value {
            Value::Null => Node::Null { location },
            Value::Bool(b) => Node::Bool { value: b, location },
            Value::Number(n) => Node::Number {
                value: n.to_string(),
                location,
            },
            Value::String(s) => Node::String { value: s, location },
            Value::Array(arr) => {
                let items: Vec<Node> = arr
                    .into_iter()
                    .enumerate()
                    .map(|(idx, v)| {
                        let mut child_loc = location.clone();
                        child_loc.json_pointer = format!("{}/{}", location.json_pointer, idx);
                        Node::from_json(v, child_loc)
                    })
                    .collect();
                Node::Array { items, location }
            }
            Value::Object(obj) => {
                let fields: HashMap<String, Node> = obj
                    .into_iter()
                    .map(|(k, v)| {
                        let mut child_loc = location.clone();
                        child_loc.json_pointer = format!("{}/{}", location.json_pointer, escape_json_pointer(&k));
                        (k, Node::from_json(v, child_loc))
                    })
                    .collect();
                Node::Object { fields, location }
            }
        }
    }

    /// Convert to serde_json::Value (for compatibility)
    pub fn to_json(&self) -> Value {
        match self {
            Node::Null { .. } => Value::Null,
            Node::Bool { value, .. } => Value::Bool(*value),
            Node::Number { value, .. } => {
                // Try to parse as i64 first, then f64
                if let Ok(i) = value.parse::<i64>() {
                    Value::Number(serde_json::Number::from(i))
                } else if let Ok(f) = value.parse::<f64>() {
                    Value::Number(serde_json::Number::from_f64(f).unwrap())
                } else {
                    Value::String(value.clone())
                }
            }
            Node::String { value, .. } => Value::String(value.clone()),
            Node::Array { items, .. } => {
                let arr: Vec<Value> = items.iter().map(|n| n.to_json()).collect();
                Value::Array(arr)
            }
            Node::Object { fields, .. } => {
                let obj: serde_json::Map<String, Value> = fields
                    .iter()
                    .map(|(k, v)| (k.clone(), v.to_json()))
                    .collect();
                Value::Object(obj)
            }
        }
    }

    /// Create a null node
    pub fn null(location: Location) -> Self {
        Node::Null { location }
    }

    /// Create a boolean node
    pub fn bool(value: bool, location: Location) -> Self {
        Node::Bool { value, location }
    }

    /// Create a number node
    pub fn number(value: String, location: Location) -> Self {
        Node::Number { value, location }
    }

    /// Create a string node
    pub fn string(value: String, location: Location) -> Self {
        Node::String { value, location }
    }

    /// Create an array node
    pub fn array(items: Vec<Node>, location: Location) -> Self {
        Node::Array { items, location }
    }

    /// Create an object node
    pub fn object(fields: HashMap<String, Node>, location: Location) -> Self {
        Node::Object { fields, location }
    }
}

/// Escape a string for JSON Pointer usage
fn escape_json_pointer(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_location_display() {
        let loc = Location::unknown();
        assert_eq!(format!("{}", loc), "");

        let loc = Location::new(1, 5, "/foo".to_string());
        assert_eq!(format!("{}", loc), "line 1, column 5 (/foo)");

        let loc = Location::new(1, 5, String::new());
        assert_eq!(format!("{}", loc), "line 1, column 5");
    }

    #[test]
    fn test_node_null() {
        let node = Node::null(Location::unknown());
        assert!(node.is_null());
        assert!(!node.is_bool());
        assert_eq!(node.to_json(), Value::Null);
    }

    #[test]
    fn test_node_bool() {
        let node = Node::bool(true, Location::unknown());
        assert!(node.is_bool());
        assert_eq!(node.as_bool(), Some(true));
        assert_eq!(node.to_json(), Value::Bool(true));
    }

    #[test]
    fn test_node_string() {
        let node = Node::string("test".to_string(), Location::unknown());
        assert!(node.is_string());
        assert_eq!(node.as_str(), Some("test"));
        assert_eq!(node.to_json(), Value::String("test".to_string()));
    }

    #[test]
    fn test_node_number() {
        let node = Node::number("42".to_string(), Location::unknown());
        assert!(node.is_number());
        assert_eq!(node.as_str(), Some("42"));
        assert_eq!(node.to_json(), Value::Number(serde_json::Number::from(42i64)));
    }

    #[test]
    fn test_node_array() {
        let loc = Location::new(1, 1, "/arr".to_string());
        let items = vec![
            Node::string("a".to_string(), loc.clone()),
            Node::string("b".to_string(), loc.clone()),
        ];
        let node = Node::array(items, loc);
        assert!(node.is_array());
        assert_eq!(node.as_array().map(|a| a.len()), Some(2));
    }

    #[test]
    fn test_node_object() {
        let loc = Location::new(1, 1, "/obj".to_string());
        let mut fields = HashMap::new();
        fields.insert("key".to_string(), Node::string("value".to_string(), loc.clone()));
        let node = Node::object(fields, loc);
        assert!(node.is_object());
        assert_eq!(node.get("key").and_then(|n| n.as_str()), Some("value"));
    }

    #[test]
    fn test_from_json_object() {
        let json = serde_json::json!({
            "name": "test",
            "count": 42
        });
        let loc = Location::new(1, 1, "#".to_string());
        let node = Node::from_json(json, loc);

        assert!(node.is_object());
        assert_eq!(node.get("name").and_then(|n| n.as_str()), Some("test"));
        assert_eq!(node.get("count").and_then(|n| n.as_str()), Some("42"));
    }

    #[test]
    fn test_from_json_array() {
        let json = serde_json::json!(["a", "b", "c"]);
        let loc = Location::new(1, 1, "/arr".to_string());
        let node = Node::from_json(json, loc);

        assert!(node.is_array());
        assert_eq!(node.as_array().map(|a| a.len()), Some(3));
    }

    #[test]
    fn test_round_trip_conversion() {
        let original = serde_json::json!({
            "string": "test",
            "number": 42,
            "bool": true,
            "null": null,
            "array": [1, 2, 3],
            "object": {"nested": "value"}
        });

        let loc = Location::new(1, 1, "#".to_string());
        let node = Node::from_json(original.clone(), loc);
        let converted = node.to_json();

        assert_eq!(original, converted);
    }
}
