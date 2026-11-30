# Deployment

`infrastructure::DeploymentManager` defaults to **single instance**.

- Zero downtime is **not** claimed for single instance
- Rolling / Blue-Green are prepared but enabled only when ≥ 2 instances exist
- No paid host is auto-selected
- Production GitHub workflow requires manual approval (`environment: production`)
