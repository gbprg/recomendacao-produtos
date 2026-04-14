use recomedacao_produtos::models::Product;
use recomedacao_produtos::catalog::Catalog;
use recomedacao_produtos::graph::RecommendationGraph;

fn main() {
    println!("=== MegaStore Search & Recommendation System ===");

    let mut catalog = Catalog::new();
    let mut rec_graph = RecommendationGraph::new();

    let p1 = Product::new("P1", "Smartphone X", "TechCorp", "Eletrônicos", 1999.99);
    let p2 = Product::new("P2", "Fone Bluetooth", "SoundMax", "Eletrônicos", 199.99);
    let p3 = Product::new("P3", "Camiseta Básica", "Style Co", "Vestuário", 49.99);
    let p4 = Product::new("P4", "Capa Anti-Impacto para Smartphone X", "Protec", "Acessórios", 89.99);

    catalog.add_product(p1);
    catalog.add_product(p2);
    catalog.add_product(p3);
    catalog.add_product(p4);

    rec_graph.add_relation("P1", "P2", 10); 
    rec_graph.add_relation("P1", "P4", 5);

    println!("\\n[1] TEST: Hash Table Indexed Keyword Search (O(1))");
    let results = catalog.search("Smartphone");
    println!("Results for 'Smartphone':");
    for p in results {
        println!("- [{}] {} (Brand: {}, Category: {})", p.id, p.name, p.brand, p.category);
    }

    println!("\\n[2] TEST: Graph Relationship Recommendation (O(V+E))");
    println!("Users who bought 'Smartphone X' also bought:");
    let recs = rec_graph.get_recommendations("P1", 2);
    for r_id in recs {
        if let Some(p) = catalog.get_product(&r_id) {
            println!("- {}", p.name);
        }
    }
    
    println!("\\nSystem Ready! Catalog and Recommendation engine initialized.");
}
