use actix_web::{App, HttpServer};
use openssl::ssl::{SslAcceptor, SslFiletype, SslMethod};
use sistema_de_gestion_para_clanes_de_raid::http::routes::web::all_routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {

    if let Err(err) = sistema_de_gestion_para_clanes_de_raid::db::connection::mongo::init().await {
        eprintln!("Error al conectar a MongoDB: {}", err);
        std::process::exit(1);
    }

    println!("✅ Conexión MongoDB inicializada.");
   
   let mut builder = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
    builder
        .set_private_key_file(".certs/key.pem", SslFiletype::PEM)
        .unwrap();
    builder.set_certificate_chain_file(".certs/cert.pem").unwrap();

    HttpServer::new(|| {
        App::new().configure(all_routes)
    })
    .bind_openssl("127.0.0.1:8080", builder)?
    .workers(4)
    .run()
    .await
}

/*
 * crear un sertificado temporal para testing
openssl req -x509 -newkey rsa:4096 -keyout key.pem -out cert.pem \
  -days 365 -sha256 -subj "/C=CN/ST=Fujian/L=Xiamen/O=TVlinux/OU=Org/CN=muro.lxd"
*/