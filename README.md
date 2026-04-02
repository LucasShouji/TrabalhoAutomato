# Trabalho de Autômato (AFD em Rust)

**Integrantes da Equipe:**
- Caio Gabriel Duque Cotting
- Lucas Shouji Nishizawa
- Paulo Sergio Theodoro
- Victor Gomes Cardoso

Este projeto implementa um **Autômato Finito Determinístico (AFD)** em Rust para reconhecer cadeias sobre o alfabeto `{a, b}`.

## Regra de Aceitação

O autômato aceita uma entrada quando:

- a quantidade de `a` é **par**;
- a quantidade de `b` é **par**.

Em outras palavras, a linguagem reconhecida é formada pelas strings em que ambos os contadores (`a` e `b`) terminam em paridade par.

## Estados

O AFD usa 4 estados, representando a paridade de contagem de `a` e `b`:

- `q0`: (`a` par, `b` par) -> **estado inicial e final**
- `q1`: (`a` ímpar, `b` par)
- `q2`: (`a` par, `b` ímpar)
- `q3`: (`a` ímpar, `b` ímpar)

## Estrutura do Projeto

- `src/afd.rs`: definição da struct `AFD`, construtor e função `aceita`.
- `src/main.rs`: configuração do autômato (estados, alfabeto e transições) e execução de testes.

## Tutorial: Instalar Rust e Rodar o Projeto

### 1) Instalar o Rust

O Rust é instalado com o `rustup`, que também instala o `cargo` (gerenciador de pacotes e builds).

### Windows

1. Acesse: https://www.rust-lang.org/tools/install
2. Baixe e execute o instalador `rustup-init.exe`.
3. Aceite a instalação padrão (opção recomendada).
4. Feche e reabra o terminal após a instalação.

### Linux e macOS

No terminal, execute:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Depois, siga as instruções da instalação e reinicie o terminal.

### 2) Verificar se deu certo

No terminal, execute:

```bash
rustc --version
cargo --version
```

Se aparecer a versão dos dois comandos, a instalação está correta.

### 3) Rodar este projeto

1. Abra um terminal na pasta raiz do projeto.
2. Execute:

```bash
cargo run
```

Esse comando compila e executa o programa.

### 4) (Opcional) Gerar executável otimizado

Para compilar em modo de release:

```bash
cargo build --release
```

Executável gerado:

- Windows: `target/release/automato.exe`
- Linux/macOS: `target/release/automato`

## Exemplo de Saída

Algumas entradas avaliadas pelo programa:

- `""` -> ACEITA
- `"aa"` -> ACEITA
- `"bb"` -> ACEITA
- `"abab"` -> ACEITA
- `"aaa"` -> REJEITA
- `"aabbc"` -> REJEITA (contém símbolo fora do alfabeto)

## Observação

Se a string tiver qualquer símbolo fora de `{a, b}`, a execução é rejeitada automaticamente por não existir transição válida.
