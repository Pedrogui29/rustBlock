// src/main.rs (versão corrigida)

// A função agora "pega emprestado" o valor, em vez de tomar posse.
// Note o '&' no tipo do parâmetro: &String.
fn imprimir_dados(info: &String) {
    println!("Dentro da função, lendo a referência: '{}'", info);
} // A função termina, a referência 'info' sai de escopo, mas o valor original não é afetado.

fn main() {
    let dados: String = String::from("Segurança");

    // Passamos uma REFERÊNCIA para 'dados' usando o '&'.
    // A propriedade NÃO é movida. 'main' continua sendo a proprietária.
    imprimir_dados(&dados);

    // TUDO CERTO! Como 'main' nunca perdeu a posse, 'dados' continua válida e pode ser usada.
    println!("Usando 'dados' de novo em main: '{}'", dados);
}