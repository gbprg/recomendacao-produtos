use recomedacao_produtos::models::Product;
use recomedacao_produtos::catalog::Catalog;
use recomedacao_produtos::graph::RecommendationGraph;

#[test]
fn test_search_and_recommendation_flow() {
    let mut catalog = Catalog::new();
    let mut rec_graph = RecommendationGraph::new();

    let p1 = Product::new("1", "TV 55 Polegadas", "Samsung", "Eletrônicos", 2500.00);
    let p2 = Product::new("2", "Home Theater", "JBL", "Audio", 800.00);
    let p3 = Product::new("3", "Cabo HDMI", "Generico", "Acessórios", 30.00);

    catalog.add_product(p1);
    catalog.add_product(p2);
    catalog.add_product(p3);

    let results = catalog.search("TV");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, "1");

    let results_cat = catalog.search("aCeSsóRiOs"); 
    assert_eq!(results_cat.len(), 1);
    assert_eq!(results_cat[0].id, "3");

    rec_graph.add_relation("1", "2", 10);
    rec_graph.add_relation("1", "3", 5);

    let recs = rec_graph.get_recommendations("1", 2);
    assert_eq!(recs.len(), 2);
    assert_eq!(recs[0], "2"); 
    assert_eq!(recs[1], "3");
}
