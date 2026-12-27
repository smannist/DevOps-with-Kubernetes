# Ping-pong-app

Responds with `pong N` to `GET /pingpong`, where N counts the requests.

## Running locally

```
cargo run
```

## Running with Docker

```
docker build -t smannist/ping-pong-app:1.9 .
docker run -p 3000:3000 smannist/ping-pong-app:1.9
```

## Deploying to Kubernetes

Shares the ingress with Log-output (`../log-output/manifests/ingress.yaml`).

```
kubectl apply -f manifests/
kubectl apply -f ../log-output/manifests/
```

Open http://localhost:8081/pingpong
