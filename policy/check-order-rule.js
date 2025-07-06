const express = require('express');
const jwt = require('jsonwebtoken');
const { Buffer } = require('buffer');
require('dotenv').config();

/*
    This is a example Rule Server to demonstrate the use of policies in Sodot Exchange API Vault.

    * It consists of two endpoints:
        * 1. /public_key: Returns the public key stored in the environment variable ES256_PUBLIC and match the private key being used to sign JWT responses.
        * 2. /validate_transaction: Validates the policy logic - here it only checks that the user don't try to sell / buy over 0.5 a BTC.
    * The server also fetches public keys from three different Vertex servers and uses them to verify incoming JWTs.
    * The server uses the ES256 algorithm for signing and verifying JWTs.
    
    To learn more about policies in Sodot Exchange API Vault, please refer to the documentation: https://docs.sodot.dev/vertex/policies/overview
*/


function validateRequiredEnvVars() {
    const requiredEnvVars = [
        'ES256_PRIVATE_HEX',
        'ES256_PUBLIC',
        'VERTEX_0_URL',
        'VERTEX_1_URL',
        'VERTEX_2_URL'
    ];

    const missingEnvVars = [];

    for (const envVar of requiredEnvVars) {
        if (!process.env[envVar]) {
            missingEnvVars.push(envVar);
        }
    }

    if (missingEnvVars.length > 0) {
        throw new Error(`Missing required environment variables: ${missingEnvVars.join(', ')}`);
    }
}

try {
    validateRequiredEnvVars();
    console.log('All required environment variables are present');
} catch (error) {
    console.error('ERROR: Environment variable validation failed');
    console.error(error.message);
    process.exit(1);
}

const app = express();
const port = 80;

app.use(function (req, res, next) {
    req.decodedBody = '';
    req.setEncoding('utf8');
    req.on('data', function (chunk) {
        req.decodedBody += chunk;
    });
    req.on('end', function () {
        next();
    });
});

app.get('/health', (req, res) => {
    res.send('Hello World!');
});

app.get('/public_key', (req, res) => {
    console.log('Received request for public key');
    res.send(process.env.ES256_PUBLIC);
});

async function getVertexPubkeys() {
    let vertexPubkeys = [];
    const vertexUrls = [process.env.VERTEX_0_URL, process.env.VERTEX_1_URL, process.env.VERTEX_2_URL];

    for (let i = 0; i < 3; i++) {
        const response = await fetch(`${vertexUrls[i]}/identity-pubkey`);
        if (response.ok) {
            const data = await response.text();
            vertexPubkeys.push(data);
            console.log(`Fetched public key from vertex ${i}: ${data}`);
        } else {
            console.error(`Failed to fetch public key from vertex ${i}: ${response.statusText}`);
        }

    }
    return vertexPubkeys;
}

app.post('/validate_transaction', async (req, res) => {
    console.log('Received request to validate a trade transaction');
    let signRequest = '';
    let validated = false;


    // Fetch the vertex public keys from the cache or fetch them if not available
    let pubkeys = app.get('vertexPubkeys');
    if (!pubkeys) {
        console.log('Fetching public keys from vertex');
        pubkeys = await getVertexPubkeys();
        app.set('vertexPubkeys', pubkeys);
    }

    // Loop through the public keys and try to verify the JWT signature
    // In a real-world scenario, you would want to run a different rule server for each vertex and therefore use only the public key of one vertex
    // Here we're using all three vertex public keys just for demonstration purposes
    for (let i = 0; i < pubkeys.length; i++) {
        const pubkey = pubkeys[i];
        console.log(`Trying to verify with public key ${pubkey}`);
        try {
            signRequest = jwt.verify(req.decodedBody, pubkey);
            validated = true;
            console.log(`Verification succeeded with key ${pubkey}`);
            break;
        } catch (error) {
            console.log(`JWT Verification failed for JWT: ${req.decodedBody} with key ${pubkey}: ${error.message}`);
        }
    }

    if (!validated) {
        console.log('Failed to verify JWT with all public keys, rejecting request with 401');
        res.sendStatus(401);
        return;
    }

    if (signRequest) {
        const { request_id, request } = signRequest;
        const { msg } = request;
        console.log('Validating this msg', msg);

        let params = {};

        const decodedMsg = Buffer.from(request.msg, 'hex').toString('utf8');
        const paramsStr = decodedMsg.split('&');
        for (let paramPair of paramsStr) {
            const [key, value] = paramPair.split('=');
            params[key] = decodeURIComponent(value);
        }

        let result = {};
        if (params['type'] === 'MARKET' && params['symbol'] === "BTCUSDT" && parseFloat(params['quantity']) > 0.5) {
            console.log('Rejecting order because it exceeds the limit', params);
            result = {
                result: 'rejected',
                reason: "Policy doesn't allow to move more than 0.5 BTC in a single order",
                request_id: request_id,
            };
        } else {
            console.log('Approving order', params);
            result = {
                result: 'approved',
                request_id: request_id,
            };
        }

        const privateKey = Buffer.from(process.env.ES256_PRIVATE_HEX, 'hex').toString('utf8');
        const jwtRes = jwt.sign(
            result,
            privateKey,
            { algorithm: 'ES256' }
        );
        console.log('Response jwtRes:', jwtRes);
        res.send(jwtRes);
    }
    else {
        res.sendStatus(400);
    }
});

app.listen(port, () => {
    console.log(`Server listening at http://0.0.0.0:${port}`);
});