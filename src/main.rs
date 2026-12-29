use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut lignes = stdin.lock().lines();

    loop {
        print!("Veux-tu quitter ? (oui/non) : ");
        io::stdout().flush()?;

        // Fin de l'entrée (Ctrl+D) : on quitte proprement.
        let Some(ligne) = lignes.next() else { break };

        match ligne?.trim().to_lowercase().as_str() {
            "oui" | "o" => break,
            "non" | "n" => continue,
            _ => println!("Réponds par oui ou non."),
        }
    }

    println!("Au revoir !");
    Ok(())
}
