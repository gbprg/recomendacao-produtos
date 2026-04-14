# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do Projeto
Este projeto tem como objetivo proporcionar um sistema de busca otimizado e um motor de recomendação em tempo real para lidar com as ineficiências identificadas no catálogo da gigante varejista "MegaStore". O sistema utiliza simultaneamente indexação em Tabelas Hash para proporcionar consultas de catálogo ultrarrápidas ($O(1)$) e Listas de Adjacência (Grafos) para gerar conexões entre itens de modo orgânico (fornecendo o mecanismo de recomendação, por exemplo, "Produtos frequentemente comprados juntos"). Esta implementação resolve a frustrante da MegaStore com a lentidão e falta de precisão da busca, gerando um ambiente propício para melhorar diretamente as taxas de conversão (CTR) de seu e-commerce.

## Tecnologias Utilizadas
*   **Rust (stable):** A linguagem principal de implementação. Utilizada pelas suas garantias inerentes de controle de memória, velocidade previsível e robustez inalienável. A biblioteca padrão (`std::collections::HashMap` e `HashSet`) atendeu integralmente as necessidades complexas do fluxo.
*   **Cargo (build system / package manager):** Como orquestrador de construção e gerenciador dos módulos independentes criados.
*   **`cargo test`:** Utilizado intensamente como ferramenta de qualidade. Testes de Integração e Testes Unitários estão hospedados na pasta `/tests` do repositório garantindo que a resolução O(1) e caminhadas O(V+E) do grafo funcionem.

## Como Executar

### Pré-requisitos
Ter o [Rust e o Cargo instalados](https://www.rust-lang.org/tools/install) localmente.

### Rodando o Sistema
Execute as instruções a partir do diretório raiz do projeto (onde se encontra o `Cargo.toml`).

```bash
# Executa a compilação do projeto com o catálogo mockado no Terminal
cargo run
```

### Executando os Testes
Esse projeto possui um conjunto de Testes de Integração (`/tests/integration_test.rs`) para validar a funcionalidade do Catalog e do RecommendationGraph sem ser necessário a execução manual visual via `run`:

```bash
# Executa todas as asserções contra as bibliotecas implementadas
cargo test
```
