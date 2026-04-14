use std::collections::{HashMap, HashSet};

pub struct RecommendationGraph {
    pub edges: HashMap<String, Vec<(String, u32)>>,
}

impl RecommendationGraph {
    pub fn new() -> Self {
        Self {
            edges: HashMap::new(),
        }
    }

    pub fn add_relation(&mut self, product_id_1: &str, product_id_2: &str, weight: u32) {
        self.edges
            .entry(product_id_1.to_string())
            .or_insert_with(Vec::new)
            .push((product_id_2.to_string(), weight));
            
        self.edges
            .entry(product_id_2.to_string())
            .or_insert_with(Vec::new)
            .push((product_id_1.to_string(), weight));
    }

    pub fn get_recommendations(&self, product_id: &str, limit: usize) -> Vec<String> {
        if let Some(adjacent) = self.edges.get(product_id) {
            let mut recommended = adjacent.clone();
            recommended.sort_by(|a, b| b.1.cmp(&a.1));

            let mut unique_recs = Vec::new();
            let mut seen = HashSet::new();
            for (id, _) in recommended {
                if !seen.contains(&id) && unique_recs.len() < limit {
                    seen.insert(id.clone());
                    unique_recs.push(id);
                }
            }
            unique_recs
        } else {
            Vec::new()
        }
    }
}
