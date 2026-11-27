use sigmaos_onlyoffice::{DocumentSession, EditorMode, OnlyOfficeConfig};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");

    match cmd {
        "editor-config" => {
            let title = args.get(2).map(String::as_str).unwrap_or("document.docx");
            let ext = title.rsplit('.').next().unwrap_or("docx");
            let cfg = OnlyOfficeConfig::new(
                "https://office.sigmaos.internal",
                "https://api.sigmaos.internal/callback",
                true,
            )
            .unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            let session = DocumentSession::new(
                "sigma_doc_1",
                title,
                ext,
                format!("https://storage.sigmaos.internal/{}", title),
                EditorMode::Edit,
                "sigma",
                "Sigma User",
            )
            .unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            println!("{}", session.to_editor_config_json(&cfg).unwrap());
        }
        _ => {
            println!("sigmaos-onlyoffice - OnlyOffice Document Server Integration");
            println!("Usage: sigmaos-onlyoffice editor-config [filename]");
        }
    }
}
