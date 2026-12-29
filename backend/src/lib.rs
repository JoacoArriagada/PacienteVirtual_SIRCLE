pub mod agentes;
pub mod app;
pub mod modules;
pub mod shared;
pub mod sqlite;
#[cfg(all(feature="dobles-m02",not(debug_assertions)))]
compile_error!("La instrumentación de dobles M02 solo se construye para pruebas de desarrollo.");
