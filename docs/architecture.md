# Arquitetura do Desenrola

## Decisão 1 — Frontend: React com Inertia, servido pelo Laravel Rust

### Quem controla o quê

| | Inertia + React (servido pelo Rust) | Next.js consumindo API Rust |
| --- | --- | --- |
| Roteamento | Rust (`src/routes/web.rs`). Cada rota aponta para um handler que escolhe o componente React e as props. | Next.js (App Router). O Rust expõe só rotas JSON (`/api/...`). |
| Renderização | React no navegador; SSR opcional via `npm run build:ssr` (Node lado a lado). | Node/Vercel (RSC + SSR) e cliente. |
| Dados | Props tipadas do handler; formulários enviam para o Rust e recebem erros de validação. | `fetch` para a API; contrato OpenAPI e cliente TypeScript gerado. |
| Autenticação | Sessão com cookie e CSRF do framework. | Token/cookie entre domínios, refresh, CORS e uma camada BFF. |
| Deploy | Um binário Rust + assets estáticos (+ worker de fila). | Dois serviços (Vercel + Rust), dois pipelines. |

### Recomendação

**Inertia + React no MVP.**

- O produto é uma aplicação autenticada. Ele não depende de SEO nem de páginas públicas renderizadas no servidor, que são o ponto forte do Next.js.
- Juros, parcelas e projeções ficam no backend. Com Inertia, o handler já devolve o resultado calculado como props, sem duplicar rotas, validação nem tipos.
- Um único deploy e uma única sessão reduzem o custo operacional de um time pequeno.
- PWA continua possível: manifest + service worker no build Vite.

**Quando reavaliar:** um app mobile nativo (Expo) ou clientes externos (MCP, assistentes) precisarão de uma API JSON. Essa API vai crescer em `src/routes/api.rs`, autenticada por `RequestGuard` (bearer/OAuth), chamando os mesmos módulos de domínio que os handlers Inertia. Isso não exige trocar o frontend web.

## Decisão 2 — Camadas do backend

- **Domínio puro em Rust** (`src/finance/`): motor de amortização, estratégias e renda necessária. Funções puras, sem I/O, com testes de referência.
- **Handlers enxutos** chamam o domínio e persistem o resultado.
- **PostgreSQL** é a fonte da verdade: dívidas, orçamento, planos, cronogramas e lançamentos.
- **Redis**: estado curto das conversas com o agente, rate limiting, cache e pub/sub para streaming. Nenhum dado financeiro vive só no Redis.
- **Filas/workflows/scheduler** do framework: lembretes, transcrição de áudio e recálculo.
- **Agente**: explica e propõe; não calcula nem grava sozinho. As tools chamam o domínio, e as escritas passam por rascunho + confirmação do usuário.

## Regras de cálculo (motor v1)

Premissas explícitas; cada plano salvo guarda `calc_version` e as entradas usadas.

1. **Dinheiro**: quantias persistidas em centavos (`i64`); taxas e intermediários em `Decimal`. Arredondamento *half-up* para centavos ao fim de cada mês.
2. **Taxa**: informada como taxa mensal efetiva. Se for anual: `i_m = (1 + i_a)^(1/12) − 1`.
3. **Mês t, por dívida**: `juros_t = round(saldo_{t−1} × i)`; `pagamento_t = min(alocado_t, saldo_{t−1} + juros_t)`; `saldo_t = saldo_{t−1} + juros_t − pagamento_t`. Juros mensais simples por período, sem pró-rata diário no v1.
4. **Alocação**: toda dívida recebe primeiro o pagamento mínimo. A sobra do orçamento vai para a dívida-alvo da estratégia. Quando uma dívida é quitada, a parcela liberada passa para a próxima (*rollover*).
   - **Avalanche**: maior taxa primeiro (desempate: menor saldo).
   - **Bola de neve**: menor saldo primeiro (desempate: maior taxa).
   - **Só mínimos**: base de comparação.
5. **Cenários**: pagamentos extras pontuais (mês, valor) e mudanças de orçamento a partir de um mês.
6. **Inviabilidade**: se o orçamento for menor que a soma dos mínimos, ou se algum saldo crescer indefinidamente, o resultado é `inviável`, acompanhado do motivo. Horizonte máximo: 600 meses.
7. **Saídas**: cronograma mês a mês por dívida, prazo (meses e data), juros totais, total pago e pagamento mensal.
8. **Renda necessária**: menor orçamento mensal (busca binária em centavos) que quita tudo em até N meses com a estratégia escolhida, somado às despesas essenciais. A fórmula Price `PMT = S·i / (1 − (1+i)^−N)` (ou `S/N` quando `i = 0`) serve de verificação para uma dívida única.
9. **Vencimentos**: dia de vencimento fixo; em meses sem esse dia, usa-se o último dia do mês.

### Invariantes testadas

- `Σ pagamentos = Σ saldos iniciais + Σ juros`
- saldo nunca negativo; taxa zero ⇒ juros zero
- casos de referência conferidos em planilha (golden tests)
