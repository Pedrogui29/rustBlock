// src/main.rs

// 2. Declaração de constantes fora da função main().
// Elas pertencem ao escopo do módulo e podem ser acessadas por qualquer função.
// A anotação de tipo (ex: f64, f32) é OBRIGATÓRIA para constantes.
// A convenção de nomenclatura é usar MAIÚSCULAS com underscores.
const PI: f64 = 3.1415;
const GRAVIDADE: f32 = 9.8;

fn main() {
    // 3. Declara uma variável para o raio e calcula a área.
    let raio = 10.0; // Rust infere o tipo f64 para 'raio', que é compatível com PI.
    
    // Usando constante PI no cálculo. O compilador substitui 'PI' pelo seu valor.
    let area = PI * raio * raio;

    // 4. Imprime o resultado formatado.
    println!("A constante PI é: {}", PI);
    println!("A constante GRAVIDADE é: {} m/s²", GRAVIDADE);
    println!("------------------------------------------------");
    println!("A área de um círculo com raio {} é: {}", raio, area);
}