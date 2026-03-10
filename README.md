# hello-rocket - Product CRUD API

Uma API de exemplo construída com **Rust**, utilizando o framework web **Rocket** e o ORM **Diesel** para gerenciar produtos em um banco de dados **SQLite**.

## 🚀 Tecnologias

- [Rust](https://www.rust-lang.org/) (Edição 2024)
- [Rocket v0.5](https://rocket.rs/) - Framework Web
- [Diesel v2.2](https://diesel.rs/) - ORM & Query Builder
- [SQLite](https://sqlite.org/) - Banco de Dados
- [Serde](https://serde.rs/) - Serialização/Deserialização JSON

## 📋 Pré-requisitos

- **Rust**: Certifique-se de ter o Rust instalado (`rustup`).
- **Diesel CLI**: Necessário para gerenciar migrações.
  ```bash
  cargo install diesel_cli --no-default-features --features sqlite
  ```

## 🛠️ Configuração Inicial

1. **Clone o repositório:**

   ```bash
   git clone <repo-url>
   cd hello-rocket
   ```

2. **Configure o ambiente:**
   Crie um arquivo `.env` na raiz do projeto:

   ```env
   DATABASE_URL="app.db"
   ```

3. **Prepare o banco de dados:**
   Execute as migrações para criar as tabelas:
   ```bash
   diesel migration run
   ```

## 🏃 Como Rodar

Para iniciar o servidor em modo de desenvolvimento:

```bash
cargo run
```

O servidor estará disponível em `http://127.0.0.1:8000`.

> [!TIP]
> A aplicação agora executa as migrações automaticamente ao iniciar. Você não precisa rodar `diesel migration run` manualmente se estiver usando Docker ou rodando o binário diretamente pela primeira vez.

## 🛰️ API Endpoints (CRUD de Produtos)

### Listar Produtos

- **Método**: `GET`
- **Rota**: `/products`
- **Resposta**: `200 OK` com lista de produtos em JSON.

### Criar Produto

- **Método**: `POST`
- **Rota**: `/products`
- **Corpo (JSON)**:
  ```json
  {
    "name": "Nome do Produto",
    "description": "Descrição opcional",
    "price": 99.99,
    "stock": 10
  }
  ```

### Buscar por ID

- **Método**: `GET`
- **Rota**: `/products/<id>`

### Atualização Parcial

- **Método**: `PATCH`
- **Rota**: `/products/<id>`
- **Corpo (JSON)**: (Qualquer campo é opcional para atualização parcial)
  ```json
  {
    "price": 79.99,
    "stock": 5
  }
  ```

### Deletar Produto

- **Método**: `DELETE`
- **Rota**: `/products/<id>`
- **Resposta**: `204 No Content`

## 📂 Estrutura do Projeto

- `src/main.rs`: Ponto de entrada e configuração do Rocket.
- `src/lib.rs`: Definições de modelos e structs de dados.
- `src/db.rs`: Operações de banco de dados com Diesel.
- `src/routes.rs`: Definição das rotas e lógica dos endpoints.
- `src/schema.rs`: Autogerado pelo Diesel para mapeamento de tabelas.
- `migrations/`: Scripts SQL de migração.
- `Rocket.toml`: Configuração do pool de conexões do Rocket.
