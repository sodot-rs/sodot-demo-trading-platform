# docker build --platform linux/amd64 --build-arg NPM_TOKEN=<token> -t sodot/demo-trading-frontend .

FROM node:18-alpine

WORKDIR /app

COPY package.json yarn.lock* ./

ARG NPM_TOKEN
ARG BACKEND_URL
RUN if [ -n "$NPM_TOKEN" ]; then \
    npm config set @sodot:registry=https://registry.npmjs.org/ && \
    npm config set //registry.npmjs.org/:_authToken=$NPM_TOKEN && \
    yarn install && \
    npm config delete //registry.npmjs.org/:_authToken; \
    else \
    echo "NPM_TOKEN not provided. Public packages only." && \
    yarn install; \
    fi

COPY . .

ENV NODE_ENV=production
RUN echo NEXT_PUBLIC_API_BASE_URL=$BACKEND_URL > .env

RUN yarn build

EXPOSE 8080

CMD ["yarn", "start"]
