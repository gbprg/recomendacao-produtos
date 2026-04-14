#[derive(Clone, Debug)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: f64,
}

impl Product {
    pub fn new(id: &str, name: &str, brand: &str, category: &str, price: f64) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            brand: brand.to_string(),
            category: category.to_string(),
            price,
        }
    }
}
