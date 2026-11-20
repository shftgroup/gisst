use search_api::MeiliIndexer;

const USAGE: &str = "Usage: init-indices MEILI_URL {MEILI_API_KEY|-}";

#[tokio::main]
async fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let url = args.first().expect(USAGE);
    let key = args
        .get(1)
        .map(|a| {
            if a == "-" {
                let mut buf = String::new();
                std::io::stdin()
                    .read_line(&mut buf)
                    .expect("Failed to read MEILI_API_KEY from stdin");
                buf
            } else {
                a.clone()
            }
        })
        .expect(USAGE);
    let key = key.trim();
    assert!(!key.is_empty(), "Failed to read MEILI_API_KEY");
    let idx = MeiliIndexer::new(url, key).expect("Failed to initialize meilisearch indexer");
    idx.init_indices()
        .await
        .expect("Failed to initialize meili indices");
}
