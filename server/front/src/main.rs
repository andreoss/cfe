use front::config::Config;

#[tokio::main]
async fn main() {
    let config = Config::from_env();
    let app = match front::App::new(&config) {
        Ok(app) => app,
        Err(error) => {
            eprintln!("front: {error}");
            std::process::exit(1);
        }
    };
    let listener = match tokio::net::TcpListener::bind(&config.bind_addr).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("front: cannot listen on {}: {error}", config.bind_addr);
            std::process::exit(1);
        }
    };
    match listener.local_addr() {
        Ok(bound) => println!("{}", front::listening(&bound)),
        Err(error) => {
            eprintln!("front: cannot read the address it was given: {error}");
            std::process::exit(1);
        }
    }
    if let Err(error) = axum::serve(listener, front::routes::router(app)).await {
        eprintln!("front: {error}");
        std::process::exit(1);
    }
}
