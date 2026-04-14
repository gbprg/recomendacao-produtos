use std::collections::HashMap;
use crate::models::Product;

pub struct Catalog {
    pub products: HashMap<String, Product>,
    pub keyword_index: HashMap<String, Vec<String>>,
}

impl Catalog {
    pub fn new() -> Self {
        Self {
            products: HashMap::new(),
            keyword_index: HashMap::new(),
        }
    }

    pub fn add_product(&mut self, product: Product) {
        let id_clone = product.id.clone();
        
        let mut tokens = Vec::new();
        for word in product.name.to_lowercase().split_whitespace() {
            tokens.push(word.to_string());
        }
        tokens.push(product.brand.to_lowercase());
        tokens.push(product.category.to_lowercase());

        for token in tokens {
            self.keyword_index.entry(token).or_insert_with(Vec::new).push(product.id.clone());
        }

        self.products.insert(id_clone, product);
    }

    pub fn search(&self, keyword: &str) -> Vec<&Product> {
        let keyword = keyword.to_lowercase();
        if let Some(ids) = self.keyword_index.get(&keyword) {
            let mut results = Vec::new();
            for id in ids {
                if let Some(product) = self.products.get(id) {
                    results.push(product);
                }
            }
            results
        } else {
            Vec::new()
        }
    }

    pub fn get_product(&self, id: &str) -> Option<&Product> {
        self.products.get(id)
    }
}
