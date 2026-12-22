# Deploy Estático na VPS

O `tetra-learn` é 100% estático (HTML, CSS, JS e WASM). Não há backend.

## Opção A: Docker (Recomendado)

### Build & Run direto
```bash
docker build -t tetra-learn:latest .
docker run -d --name tetra-learn --restart unless-stopped -p 8080:80 tetra-learn:latest
```

### Ou via Docker Compose
```bash
PORT=8080 docker compose up -d --build
```

- Healthcheck integrado em `GET /health` (`200 ok`).
- Imagem final baseada em `nginx:1.27-alpine` (~45 MB em disco, ~4 MB de RAM) com `gzip`, MIME `application/wasm` e cache otimizado.
- Para expor em HTTPS com domínio próprio na VPS, basta apontar seu reverse proxy (Nginx/Caddy/Traefik) para `http://127.0.0.1:8080`.

---

## Opção B: Build local + rsync (sem Docker)

### 1. Gerar build de produção

```bash
./scripts/build-dist.sh
```

Isso executa `clippy`, testes do core, compila o WASM com `release` (`lto = true`, `wasm-opt -Oz`) e gera a pasta `dist/`.

## 2. Enviar para a VPS

```bash
rsync -avz --delete dist/ usuario@sua-vps:/var/www/tetra-learn/
```

## 3. Configuração Nginx

```nginx
server {
    listen 80;
    server_name tetra.seudominio.com;

    root /var/www/tetra-learn;
    index index.html;

    types {
        text/html html;
        text/css css;
        application/javascript js;
        application/wasm wasm;
    }

    gzip on;
    gzip_types text/css application/javascript application/wasm;

    location = /index.html {
        add_header Cache-Control "no-cache";
    }

    location ~* \.(wasm|js|css)$ {
        add_header Cache-Control "public, max-age=31536000, immutable";
    }

    location / {
        try_files $uri $uri/ =404;
    }
}
```

> Após atualizar o site, lembre de invalidar cache do CDN (se usar) ou adicionar versão/query string se os nomes dos arquivos não tiverem hash.

## 4. Configuração Caddy

```caddyfile
tetra.seudominio.com {
    root * /var/www/tetra-learn
    encode zstd gzip
    file_server

    @index path / /index.html
    header @index Cache-Control "no-cache"

    @assets path *.wasm *.js *.css
    header @assets Cache-Control "public, max-age=31536000, immutable"
}
```
