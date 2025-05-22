FROM node:alpine

RUN mkdir -p /app
WORKDIR /app

COPY . .

RUN npm install

CMD ["node", "check-order-rule.js"]