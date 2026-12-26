# Todo-app

The port can be set with the `PORT` environment variable (NNNN, defaults to `3000`).

## Running locally e.g. PORT = 8080

```
PORT=8080 cargo run
```

## Running with Docker

```
docker build -t smannist/todo-app:1.0 .
docker run -e PORT=8080 smannist/todo-app:1.0
```

## Deploying to Kubernetes

```
kubectl apply -f manifests/deployment.yaml
kubectl logs -f deployment/todo-app-dep
```

Without the manifest:

```
kubectl create deployment todo-app --image=smannist/todo-app:1.0
kubectl logs -f deployment/todo-app
```
