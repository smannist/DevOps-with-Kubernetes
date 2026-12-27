# Todo-app

The port can be set with the `PORT` environment variable (NNNN, defaults to `3000`).

## Running locally e.g. PORT = 8080

```
PORT=8080 cargo run
```

## Running with Docker

```
docker build -t smannist/todo-app:1.5 .
docker run -e PORT=8080 -p 8080:8080 smannist/todo-app:1.5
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
kubectl logs -f deployment/todo-app-dep
```

To access it with port-forward instead e.g in port 3003:

```
kubectl get pods
kubectl port-forward <todo-app-dep-pod-name> 3003:3000
```

Without the manifest:

```
kubectl create deployment todo-app --image=smannist/todo-app:1.5
```
