// src/main.rs

fn main() {
    // 2. e 4. Declaração de variáveis com anotação de tipo explícita.
    // A variável 'idade' é declarada como mutável (mut) para atender ao passo 5.
    let mut idade: i32 = 25;
    let peso: f64 = 70.5;
    let ativo: bool = true;

    // 3. Impressão dos valores iniciais das variáveis.
    println!("Valores Iniciais:");
    println!("Idade: {}", idade);
    println!("Peso: {} kg", peso);
    println!("Está ativo? {}", ativo);

    println!("---"); // Apenas para separar a saída

    // 5. Modificando a variável mutável 'idade' e imprimindo seu novo valor.
    println!("Modificando a idade...");
    idade = 26; // Atribuindo um novo valor
    println!("Nova Idade: {}", idade);
}