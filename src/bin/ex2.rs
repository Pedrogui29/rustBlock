// src/main.rs

fn main() {
    // 1. No main(), declare uma variável x com o valor 10.
    let x = 10;
    println!("(Fora) Antes do bloco, o valor de x é: {}", x);

    // 2. Criação de um novo bloco de escopo.
    {
        // 3. Dentro do bloco, declare uma NOVA variável x com o valor 20.
        // Isto é chamado de "shadowing" (sombreamento).
        // Esta variável 'x' só existe dentro deste bloco {}.
        let x = 20;
        println!("(Dentro) Dentro do bloco, o valor de x é: {}", x);
    } // O escopo do bloco termina aqui, e a variável x = 20 é destruída.

    // 4. Fora do bloco, imprima o valor da variável x original.
    println!("(Fora) Depois do bloco, o valor de x é: {}", x);
}