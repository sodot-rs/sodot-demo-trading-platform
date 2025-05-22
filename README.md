# Sodot Demo Trading Platform

The example project demonstrates how to integrate the [Sodot Exchange API Vault](https://docs.sodot.dev/exchange-api-vault/intro) with a full trading platform.
It utilizes MPC for importing, storing and signing with exchange API keys.

The aim of this project is to provide a reference implementation for users of Sodot Exchange API Vault who wish to allow their users to securely import an exchange API Key into their platform. As well as perform trading operations on behalf of the end-user without exposing the API key to the trading platform's trading infra.

It uses the [Sodot HMAC Key Sharing SDK](https://docs.sodot.dev/exchange-api-vault/hmac-key-sharing-sdk) to split the API key into three encrypted shards, which are then imported into three MPC signer servers ([Vertex](https://docs.sodot.dev/vertex/overview)) running in secure enclaves (a.k.a TEEs). The Vertex servers are used to sign trading requests using MPC (Multi-Party Computation) without exposing the API key to the trading platform's backend.

For HFT, trading is performed without any added latency. Since, Websocket and FIX APIs only require a signature to be attached to a "logon" message sent at the beginning of the session. All other orders do not require any additional signing. The signature is valid for the entire session.

## Disclaimer

> [!CAUTION]
> This project is intended for demonstration purposes only and should not be used in production without proper security measures and testing.

## Demo Flow

The flow of the demo trading platform is as follows:

1. An end-user inputs their API key from an exchange (in this example, only Binance testnet is used).
   1. In practice, the end-user would be either your customer (providing you with their API key to trade on their behalf) or an employee (if you are trading funds from your own accounts).
1. The API key is split into 3 encrypted shards right at the end-user's browser.
1. These encrypted shards are then sent to the trading platform's backend and imported directly into three Vertex servers.
1. Each vertex server then decrypts its key shard within its secure enclave (a.k.a TEEs).
1. When the end-user wishes to trade on the platform, the platform's backend does not directly access the end-user's API key, as is commonly done when using a Secrets Manager or KMS for storing the exchange API keys, it calls the Vertex API to sign the request.
1. Each vertex server has a policy set that enforces that only trades that amount to <0.5 BTC can be made.
1. If the trading request complies with the above policy, the request is signed via MPC.
1. The trading platform backend then receives the signature and sends the signed request to exchange successfully.

> [!NOTE]
> A live version of this demo is hosted at: [**demo-trading-platform.sodot.dev**](https://demo-trading-platform.sodot.dev/)

<br />

![Demo Main Screen](assets/demo-main-screen.png)

## Project Architecture

The project is structured as follows:

1. **Frontend**

   - Built with Next.js, a React framework for server-side rendering and static site generation.
   - Utilizes Mantine for UI components and styling.
   - Integrates with [Sodot HMAC Key Sharing SDK](https://docs.sodot.dev/exchange-api-vault/hmac-key-sharing-sdk).

2. **HMAC Key Sharing**

   - Handles splitting the API key into three encrypted shards.

3. **Backend**

   - Uses Rust for server-side logic.
   - Integrates with a [policy server](https://docs.sodot.dev/vertex/policies/rule_server) and Binance API.
   - Handles API key management using the [vertex](https://docs.sodot.dev/vertex/overview) (an MPC signer server) if the policy allows the transaction.

4. **Policy Server**

   - Creates and stores a [policy](https://docs.sodot.dev/vertex/policies/overview) with any custom logic.
   - The Vertex sets and enforces policies on all API keys at the trading platform's end, independently from the exchange.

5. **Vertex**

   - The vertex is used for secure key share storage and MPC signing on the server side.

6. **Binance API**
   - Binance's official Testnet API for all trading operations.

### Architecture Diagram

```mermaid
graph TD
    A[Frontend] -->|Integrates with| B[HMAC Key Sharing SDK]
    B -->|Splits API Keys and returns them back| A
    A --> C[Backend]
    C -->|Communicates with| F[Binance API]
    C --> Vertices
    Vertices -->|Enforces Policies| D[Policy Server]

    subgraph Vertices
        E1[Vertex 1]
        E2[Vertex 2]
        E3[Vertex 3]
    end
```

# Running The Project Locally

## Prerequisites

### Vertex Servers

To run this project, you must have access to three Vertex API servers already deployed in the cloud. You need:

1. The URLs of all three Vertex servers (these are currently hardcoded in the policy service)
2. API keys with appropriate permissions (`SystemAdmin` or `PoliciesManager`)
3. Network connectivity between your host and the Vertex servers

### Technical Requirements

- Rust (latest stable version)
- Node.js (v20+)
- npm/yarn
- Docker and Docker Compose
- Public IP address or domain accessible from the internet

## Repository Structure

```
.
├── frontend                   # Web UI
├── demo-trading-backend       # Trading backend service
├── binance-sdk                # Binance API SDK implementation being used by the backend
├── exchange-api-vault-client # Vertex example client lib that implements all the necessary APIs being used by the backend
├── policy                     # An exapmple rule server
├── exchange-api-vault-integration-tests # Integration tests
└── docker-compose.yml
```

## Running with Docker Compose

The easiest way to run the entire application stack (frontend + backend) is with Docker Compose:

> [!NOTE]
> While we do recommend to start with the pre-configured policy server we've deployed, you can define your own policy server by following the docs [here](https://docs.sodot.dev/vertex/policies/overview).

1. **Create `.env` file** with required environment variables:

```bash
cat > .env << EOF
NPM_TOKEN=<NPM_TOKEN>
VERTEX_ADDRESS_0=demo-exchange-vault-0.sodot.dev
VERTEX_API_KEY_0=<API_KEY_0>

VERTEX_ADDRESS_1=demo-exchange-vault-1.sodot.dev
VERTEX_API_KEY_1=<API_KEY_1>

VERTEX_ADDRESS_2=demo-exchange-vault-2.sodot.dev
VERTEX_API_KEY_2=<API_KEY_2>
EOF
```

Use the NPM token and the three API keys provided by the Sodot team.  
If you wish to run with local Vertex servers, update the addresses accordingly and provide an admin user's API key.

In real-world scenarios, an admin user is not required for trading operations. However, in this demo, an admin user is needed to showcase administrative actions such as setting up clusters and policies as well.

1. **Launch all services**:

   ```bash
   docker compose up -d
   ```

   Now you can access the frontend at [http://localhost:8080](http://localhost:8080).

1. **View logs**:

   ```bash
   docker compose logs -f
   ```

1. **Stop all services**:

   ```bash
   docker compose down
   ```
