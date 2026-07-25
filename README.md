# Investment Tracker

> Uma aplicação **Fullstack** desenvolvida com **Rust**, conectando API,
> banco de dados, autenticação e interface web.

Aplicação web em **Rust** para cadastrar e acompanhar ativos de investimento
(ações, FIIs, renda fixa, criptomoedas, ETFs, etc.), com autenticação de
pessoas usuárias e um dashboard com o valor total da carteira.

## O que o projeto faz

- Permite que uma pessoa **crie uma conta** e **faça login** (`/register`,
  `/login`), com sessão mantida por um token JWT guardado em cookie
  `HttpOnly` — sem isso, o acesso às demais páginas é bloqueado.
- Depois de logada, a pessoa cai em um **dashboard** (`/dashboard`) que
  mostra: valor total investido, valor atual de mercado da carteira e o
  resultado (lucro/prejuízo) consolidado, além de uma tabela com todos os
  ativos cadastrados e o resultado individual de cada um.
- Permite **cadastrar, editar e excluir ativos** de investimento
  (`/assets/...`), cada um com nome, ticker, tipo, quantidade, preço de
  compra e preço atual. Cada ativo pertence a uma única conta — ninguém
  consegue ver ou editar ativos de outra pessoa.
- Valida os dados no servidor (e-mail, senha, campos numéricos dos ativos)
  e reexibe os formulários com mensagens de erro claras quando algo está
  incorreto.

## Tecnologias usadas

| Camada              | Tecnologia                                   |
|---------------------|-----------------------------------------------|
| Framework web       | [Axum](https://github.com/tokio-rs/axum) 0.7 |
| Banco de dados      | PostgreSQL (via [SQLx](https://github.com/launchbadge/sqlx), queries assíncronas em runtime, sem macros de compile-time) |
| Templates HTML      | [Askama](https://github.com/djc/askama)      |
| Autenticação        | JWT ([jsonwebtoken](https://github.com/Keats/jsonwebtoken)) guardado em cookie `HttpOnly` (via `axum-extra`) |
| Hash de senha       | [bcrypt](https://github.com/Keats/rust-bcrypt) |
| Banco em containers | Docker / docker-compose                      |
| Testes              | Testes de integração (`tests/`) com `tower::ServiceExt` + `#[sqlx::test]`, e testes unitários (senha/JWT) |
| Runtime assíncrono  | Tokio                                        |

### Organização do projeto

```
src/
├── main.rs              # Ponto de entrada: carrega config, conecta ao banco, sobe o servidor
├── lib.rs                # Declaração dos módulos + função build_app() (usada também nos testes)
├── config.rs             # Leitura de variáveis de ambiente (.env)
├── db.rs                 # Criação do pool de conexões + execução das migrations
├── error.rs              # AppError: erro único da aplicação, convertido em resposta HTTP
├── render.rs             # Helper para renderizar templates Askama como Response
├── models/
│   ├── user.rs           # Struct User + queries (criar, buscar por e-mail/id)
│   └── asset.rs          # Struct Asset + queries (CRUD) + cálculos (valor total, lucro)
├── auth/
│   ├── password.rs       # hash_password / verify_password (bcrypt)
│   └── jwt.rs             # encode_token / decode_token (JWT)
├── middleware/
│   └── auth_middleware.rs # Extractor AuthUser: lê o cookie, valida o JWT, identifica o usuário
└── routes/
    ├── auth_routes.rs     # /, /register, /login, /logout
    ├── dashboard_routes.rs# /dashboard (resumo da carteira)
    └── asset_routes.rs    # /assets/* (CRUD de ativos)

templates/                 # Páginas HTML (Askama)
migrations/                 # Migrations SQL (SQLx)
tests/integration_test.rs   # Testes de ponta a ponta das rotas principais
```

A ideia da organização é que cada módulo tenha uma responsabilidade clara:
**routes** só orquestram (extraem dados da requisição, chamam os models,
escolhem o que renderizar), **models** concentram todo o SQL, **auth** cuida
só de senha/token, e **middleware** cuida só da extração da pessoa usuária
autenticada a partir da requisição.

## Como executar a aplicação

### 1. Subir o banco de dados com Docker

```bash
docker compose up -d
```

Isso sobe um PostgreSQL 16 na porta `5432`, com usuário/senha/banco já
configurados para bater com o `.env.example`.

### 2. Configurar as variáveis de ambiente

```bash
cp .env.example .env
```

Ajuste `JWT_SECRET` para um valor aleatório antes de usar em produção.

### 3. Rodar a aplicação

```bash
cargo run
```

As migrations em `migrations/` rodam automaticamente na inicialização
(`sqlx::migrate!` dentro de `db::init_pool`). O servidor sobe em
`http://localhost:3000`. Acesse essa URL no navegador, crie uma conta em
`/register` e você já cai direto no dashboard.

## Qual melhoria você implementou

Além da base pedida (CRUD de ativos, autenticação com JWT/cookie, páginas em
Askama, banco em Docker), evoluí o projeto nas seguintes frentes:

- **Dashboard mais completo**: cartões de resumo com valor total investido,
  valor atual de mercado e resultado (lucro/prejuízo) da carteira inteira,
  além da tabela de ativos já mostrar o resultado individual de cada
  posição (valor e percentual);
- **Cálculo do valor total da carteira**: a lógica fica centralizada no
  model `Asset` (`current_value`, `invested_value`, `profit`,
  `profit_percentage`, `total_value`, `total_profit`), reaproveitada tanto
  pelo dashboard quanto pelos testes;
- **Novos dados nos ativos**: em vez de só nome/quantidade, cada ativo tem
  também tipo (ação, FII, renda fixa, cripto, ETF, outro), preço de compra
  e preço atual separados — o que é o que permite calcular o resultado;
- **Formulário único reaproveitado**: `asset_form.html` serve tanto para
  criar quanto para editar um ativo, evitando duplicar template;
- **Validações e mensagens de erro no servidor**: nome/e-mail obrigatórios,
  senha com no mínimo 6 caracteres, confirmação de senha, e-mail duplicado,
  e campos numéricos de ativos (quantidade e preços precisam ser números
  válidos e maiores que zero). Em qualquer erro, o formulário volta
  preenchido com os dados já digitados e uma mensagem específica do
  problema, em vez de um erro genérico;
- **Testes novos**: cobertura de registro (sucesso e e-mail duplicado),
  login com senha errada, proteção de rota autenticada e criação de ativo
  refletindo no dashboard, além de testes unitários de hash de senha e JWT;
- **README** documentando arquitetura, execução, testes e decisões do
  projeto.

## Como testar sua versão

Os testes de integração usam `#[sqlx::test]`, que cria automaticamente um
banco de dados isolado (e roda as migrations) para cada teste — por isso
também é necessário ter o Postgres do `docker compose` no ar e a variável
`DATABASE_URL` configurada:

```bash
docker compose up -d
export DATABASE_URL=postgres://investment_user:investment_pass@localhost:5432/investment_tracker
cargo test
```

Isso roda:

- **Testes de integração** (`tests/integration_test.rs`), simulando
  requisições HTTP reais contra a aplicação (sem precisar de um servidor
  no ar): cadastro de usuário, rejeição de e-mail duplicado, login com
  senha errada, bloqueio do dashboard sem autenticação, e criação de um
  ativo aparecendo corretamente no dashboard (nome, ticker em maiúsculas e
  valor de mercado calculado);
- **Testes unitários** dentro de `src/auth/password.rs` e `src/auth/jwt.rs`,
  validando o hash/verificação de senha e a geração/validação do token
  JWT (incluindo rejeição de token assinado com segredo diferente).

Também dá para testar manualmente pelo navegador: suba o banco, rode
`cargo run`, acesse `http://localhost:3000`, crie uma conta, cadastre
alguns ativos e veja o dashboard recalculando o valor total e o resultado.

## O que você aprendeu durante o desafio

Alguns dos principais aprendizados construindo este projeto:

- **Como organizar uma aplicação Axum em camadas** — separar rotas
  (orquestração), models (acesso a dados) e autenticação em módulos
  próprios deixa cada arquivo pequeno e fácil de entender, e facilita
  escrever testes de integração sem duplicar lógica;
- **Autenticação stateless com JWT em cookie**: entender a diferença entre
  guardar sessão no servidor e guardar um token assinado no cliente, e
  como implementar um extractor customizado do Axum (`FromRequestParts`)
  para reaproveitar a verificação de autenticação em qualquer rota
  protegida, sem repetir código;
- **SQLx sem macros de compile-time**: usar `query_as` com bind de
  parâmetros em vez de `query_as!` evita precisar de um banco de dados
  disponível no momento da compilação, o que é mais simples para quem vai
  clonar o projeto — o custo é perder a checagem de SQL em tempo de
  compilação;
- **Renderização de HTML tipada com Askama**: em vez de montar strings de
  HTML na mão, os templates são checados pelo compilador (nomes de campos,
  tipos), o que evita vários erros bobos de template quebrado;
- **Modelagem de cálculos financeiros simples**: centralizar o cálculo de
  valor investido, valor de mercado e lucro/prejuízo em métodos do próprio
  model, para não espalhar essa conta em vários lugares do código (rotas,
  templates, testes);
- **Testes de integração de ponta a ponta em Rust**: usar
  `tower::ServiceExt::oneshot` para simular requisições HTTP completas
  contra o `Router` de verdade, e `#[sqlx::test]` para isolar cada teste em
  um banco de dados próprio, sem precisar subir um servidor real nem
  limpar tabelas manualmente entre os testes.

## Possíveis próximos passos

Ideias que ficaram de fora desta versão, mas seriam evoluções naturais:

- Usar `rust_decimal`/`NUMERIC` em vez de `f64` para valores monetários,
  evitando problemas de arredondamento;
- Paginação e busca/filtro na listagem de ativos;
- Histórico de preços por ativo (em vez de só "preço atual"), com gráfico
  de evolução da carteira ao longo do tempo;
- Atualização automática do preço atual via alguma API de cotações;
- Refresh token / expiração mais curta do JWT com renovação silenciosa;
- Confirmação de e-mail no cadastro.
