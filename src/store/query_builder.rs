
/// Helper for building WHERE clauses with optional filters
/// 
/// This provides a type-safe way to build SQL WHERE clauses with optional filters,
/// avoiding string concatenation and manual parameter binding.
pub struct WhereClauseBuilder {
    conditions: Vec<String>,
    param_count: usize,
}

impl WhereClauseBuilder {
    /// Create a new WHERE clause builder
    pub fn new() -> Self {
        Self {
            conditions: Vec::new(),
            param_count: 0,
        }
    }

    /// Add an optional equality condition
    /// 
    /// If `value` is `Some`, adds `column = ?` to the WHERE clause
    /// 
    /// # Returns
    /// The parameter index (1-based) if a condition was added, None otherwise
    pub fn add_eq_opt<T: ToString>(&mut self, column: &str, value: Option<T>) -> Option<usize> {
        if let Some(_) = value {
            self.param_count += 1;
            self.conditions.push(format!("{} = ?", column));
            Some(self.param_count)
        } else {
            None
        }
    }

    /// Add an optional LIKE condition
    /// 
    /// If `value` is `Some`, adds `column LIKE ?` to the WHERE clause
    /// 
    /// # Returns
    /// The parameter index (1-based) if a condition was added, None otherwise
    pub fn add_like_opt<T: ToString>(&mut self, column: &str, value: Option<T>) -> Option<usize> {
        if let Some(_) = value {
            self.param_count += 1;
            self.conditions.push(format!("{} LIKE ?", column));
            Some(self.param_count)
        } else {
            None
        }
    }

    /// Add an optional range condition (>=)
    /// 
    /// If `value` is `Some`, adds `column >= ?` to the WHERE clause
    /// 
    /// # Returns
    /// The parameter index (1-based) if a condition was added, None otherwise
    pub fn add_gte_opt<T: ToString>(&mut self, column: &str, value: Option<T>) -> Option<usize> {
        if let Some(_) = value {
            self.param_count += 1;
            self.conditions.push(format!("{} >= ?", column));
            Some(self.param_count)
        } else {
            None
        }
    }

    /// Add an optional range condition (<=)
    /// 
    /// If `value` is `Some`, adds `column <= ?` to the WHERE clause
    /// 
    /// # Returns
    /// The parameter index (1-based) if a condition was added, None otherwise
    pub fn add_lte_opt<T: ToString>(&mut self, column: &str, value: Option<T>) -> Option<usize> {
        if let Some(_) = value {
            self.param_count += 1;
            self.conditions.push(format!("{} <= ?", column));
            Some(self.param_count)
        } else {
            None
        }
    }

    /// Build the WHERE clause string
    /// 
    /// Returns an empty string if no conditions were added, otherwise returns
    /// " AND condition1 AND condition2 ..."
    pub fn build(&self) -> String {
        if self.conditions.is_empty() {
            String::new()
        } else {
            format!(" AND {}", self.conditions.join(" AND "))
        }
    }

    /// Get the number of parameters that will be bound
    pub fn param_count(&self) -> usize {
        self.param_count
    }
}

impl Default for WhereClauseBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Apply filters to a query builder
/// 
/// This is a helper function that takes a base query and applies optional filters
/// using the WhereClauseBuilder pattern.
/// 
/// # Example
/// ```ignore
/// let mut where_builder = WhereClauseBuilder::new();
/// where_builder.add_eq_opt("mime_type", filters.mime_type.as_deref());
/// where_builder.add_like_opt("tags", filters.tag.as_deref().map(|t| format!("%\"{}\"%", t)));
/// 
/// let mut query_str = String::from("SELECT * FROM media_assets WHERE user_id = ?");
/// query_str.push_str(&where_builder.build());
/// query_str.push_str(" ORDER BY created_at DESC LIMIT ? OFFSET ?");
/// 
/// let mut query = sqlx::query::<Sqlite>(&query_str).bind(user_id);
/// // ... bind filter parameters in order ...
/// ```
#[allow(dead_code)]
pub fn apply_filters_to_query(
    base_query: &str,
    where_clause: &str,
    order_by: &str,
    _limit: i64,
    _offset: i64,
) -> String {
    format!("{} {} {} LIMIT ? OFFSET ?", base_query, where_clause, order_by)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_where_clause_builder_empty() {
        let builder = WhereClauseBuilder::new();
        assert_eq!(builder.build(), "");
        assert_eq!(builder.param_count(), 0);
    }

    #[test]
    fn test_where_clause_builder_single_condition() {
        let mut builder = WhereClauseBuilder::new();
        builder.add_eq_opt("mime_type", Some("image/jpeg"));
        assert_eq!(builder.build(), " AND mime_type = ?");
        assert_eq!(builder.param_count(), 1);
    }

    #[test]
    fn test_where_clause_builder_multiple_conditions() {
        let mut builder = WhereClauseBuilder::new();
        builder.add_eq_opt("mime_type", Some("image/jpeg"));
        builder.add_like_opt("tags", Some("%\"photo\"%"));
        builder.add_gte_opt("created_at", Some(1000));
        assert_eq!(builder.build(), " AND mime_type = ? AND tags LIKE ? AND created_at >= ?");
        assert_eq!(builder.param_count(), 3);
    }

    #[test]
    fn test_where_clause_builder_optional_filters() {
        let mut builder = WhereClauseBuilder::new();
        builder.add_eq_opt("mime_type", Some("image/jpeg"));
        builder.add_eq_opt("status", None::<&str>);
        builder.add_like_opt("tags", Some("%\"photo\"%"));
        assert_eq!(builder.build(), " AND mime_type = ? AND tags LIKE ?");
        assert_eq!(builder.param_count(), 2);
    }
}

