# Log-output

## Running locally

```
cargo run
```

## Running with Docker

```
docker build -t smannist/log-output:1.7 .
docker run -p 3000:3000 smannist/log-output:1.7
```

## Deploying to Kubernetes

Create the cluster with the Ingress mapped to port 8081:

```
k3d cluster create --port 8082:30080@agent:0 -p 8081:80@loadbalancer --agents 2
```

Deploy the app, the service and the ingress:

```
kubectl apply -f manifests/
```

Open http://localhost:8081

To check the logs:

```
kubectl logs -f deployment/log-output-dep
```

Without the manifest:

```
kubectl create deployment log-output --image=smannist/log-output:1.7
kubectl logs -f deployment/log-output
```
