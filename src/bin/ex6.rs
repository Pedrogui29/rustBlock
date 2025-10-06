// src/main.rs (versão corrigida)

fn soma(a: i32, b: i32) -> i64 {
    // Fazemos a conversão explícita (casting) de cada variável para i64.
    // Assim, a soma resulta em um i64, cumprindo a promessa da função.
    (a as i64) + (b as i64)
}

fn main() {
    let numero1 = 15;
    let numero2 = 10;
    
    // A variável 'resultado' agora será do tipo i64, inferido do retorno da função.
    let resultado = soma(numero1, numero2);
    
    println!("A soma de {} e {} é: {}", numero1, numero2, resultado);
}