# Log-output

## Running locally

```
cargo run
```

## Running with Docker

```
docker build -t smannist/log-output:1.0 .
docker run smannist/log-output:1.0
```

## Deploying to Kubernetes

```
kubectl apply -f manifests/deployment.yaml
kubectl logs -f deployment/log-output-dep
```

Without the manifest:

```
kubectl create deployment log-output --image=smannist/log-output:1.0
kubectl logs -f deployment/log-output
```
