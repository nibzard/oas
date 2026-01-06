# CI/CD Deployment Gate Examples

This document shows how to integrate oas-verify drift detection into CI/CD pipelines as a deployment gate.

## Deployment Gate Concept

A deployment gate automatically prevents deployments when schema drift is detected between your OpenAPI specification and actual API behavior.

## Exit Code Behavior

The `oas-verify drift-detect` command exits with code 1 when drift exceeds the threshold:

```bash
# Set threshold to 0 = fail on ANY drift
oas-verify drift-detect --spec openapi.yaml --traffic-log traffic.log \
  --output report.json --drift-threshold 0

# Set threshold to allow some drift
oas-verify drift-detect --spec openapi.yaml --traffic-log traffic.log \
  --output report.json --drift-threshold 5
```

## GitHub Actions Example

```yaml
name: Deploy to Production

on:
  push:
    branches: [main]

jobs:
  deployment-gate:
    name: Check Schema Drift
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install oas-verify
        run: |
          curl -L https://github.com/oas-dev/oas-verify/releases/latest/download/oas-verify-linux-amd64 -o oas-verify
          chmod +x oas-verify

      - name: Capture production traffic
        run: |
          # Download traffic logs from production monitoring
          aws s3 cp s3://api-traffic-logs/latest.json traffic.log

      - name: Detect drift (deployment gate)
        run: |
          # Fails the workflow if ANY drift is detected
          oas-verify drift-detect \
            --spec openapi.yaml \
            --traffic-log traffic.log \
            --output drift-report.json \
            --drift-threshold 0

      - name: Deploy (only runs if drift check passes)
        if: success()
        run: |
          # Deployment commands here
          kubectl apply -f deployment.yaml
```

## GitLab CI Example

```gitlab-ci
deploy:production:
  stage: deploy
  image: alpine:latest
  script:
    - apk add --no-cache curl
    - curl -L https://github.com/oas-dev/oas-verify/releases/latest/download/oas-verify-linux-amd64 -o oas-verify
    - chmod +x oas-verify
    - |
      # Deployment gate: fail if drift detected
      oas-verify drift-detect \
        --spec openapi.yaml \
        --traffic-log traffic.log \
        --output drift-report.json \
        --drift-threshold 0
    - echo "Deploying to production..."
    - kubectl apply -f deployment.yaml
  only:
    - main
```

## Jenkins Example

```groovy
pipeline {
    agent any

    stages {
        stage('Deploy Gate') {
            steps {
                script {
                    sh '''
                        oas-verify drift-detect \
                          --spec openapi.yaml \
                          --traffic-log traffic.log \
                          --output drift-report.json \
                          --drift-threshold 0
                    '''
                }
            }
        }

        stage('Deploy') {
            steps {
                sh 'kubectl apply -f deployment.yaml'
            }
        }
    }
}
```

## CircleCI Example

```yaml
version: 2.1

jobs:
  deploy-gate:
    docker:
      - image: alpine:latest
    steps:
      - checkout
      - run:
          name: Install oas-verify
          command: |
            apk add --no-cache curl
            curl -L https://github.com/oas-dev/oas-verify/releases/latest/download/oas-verify-linux-amd64 -o oas-verify
            chmod +x oas-verify
      - run:
          name: Check for drift
          command: |
            oas-verify drift-detect \
              --spec openapi.yaml \
              --traffic-log traffic.log \
              --output drift-report.json \
              --drift-threshold 0

workflows:
  deploy:
    jobs:
      - deploy-gate
      - deploy-production:
          requires:
            - deploy-gate

```

## Azure Pipelines Example

```yaml
trigger:
- main

pool:
  vmImage: 'ubuntu-latest'

steps:
- script: |
    curl -L https://github.com/oas-dev/oas-verify/releases/latest/download/oas-verify-linux-amd64 -o oas-verify
    chmod +x oas-verify
  displayName: 'Install oas-verify'

- script: |
    oas-verify drift-detect \
      --spec openapi.yaml \
      --traffic-log traffic.log \
      --output drift-report.json \
      --drift-threshold 0
  displayName: 'Deployment Gate - Check Drift'
  failOnStderr: true

- script: |
    kubectl apply -f deployment.yaml
  displayName: 'Deploy to Production'
  condition: succeeded()
```

## Threshold Strategies

### Strict Mode (Zero Tolerance)
```bash
--drift-threshold 0
```
Fails deployment on ANY detected drift. Use for production-critical APIs.

### Lenient Mode
```bash
--drift-threshold 10
```
Allows up to 10 operations with drift before failing. Useful during migrations.

### Warning-Only Mode
```bash
--drift-threshold 1000  # very high threshold
```
Generate reports without blocking. Useful for monitoring and trend analysis.

## Traffic Log Capture

To use drift detection as a deployment gate, you need to capture actual API traffic:

### Using a Reverse Proxy

```yaml
# nginx.conf
log_format traffic_log escape=json '{'
  '"method": "$request_method",'
  '"path": "$uri",'
  '"status": $status,'
  '"timestamp": "$time_iso8601",'
  '"response_body": $request_body'
'}';
```

### Using oas-verify Proxy

```bash
oas-verify proxy \
  --spec openapi.yaml \
  --listen 0.0.0.0:8080 \
  --upstream http://backend:3000 \
  --traffic-log traffic.log
```

### Cloud Native Tools

- **AWS**: CloudWatch Logs + Lambda
- **GCP**: Cloud Logging + Pub/Sub
- **Azure**: Application Insights

## Best Practices

1. **Run on every deployment**: Check drift before each production deployment
2. **Use separate thresholds**: Different thresholds for staging vs production
3. **Archive reports**: Keep drift reports for trend analysis
4. **Set up alerts**: Notify team when drift exceeds warning threshold
5. **Fix drift promptly**: Treat schema drift as a bug that needs fixing
6. **Version control specs**: Track OpenAPI changes alongside code changes

## Troubleshooting

### "Exit code 1" with no explanation
The drift threshold was exceeded. Check the output report for details:
```bash
cat drift-report.json | jq '.operations | map(select(.drift_count > 0))'
```

### False positives
If drift detection is flagging acceptable changes:
1. Update the OpenAPI spec to match reality
2. Or increase the threshold temporarily during migrations

### Missing traffic logs
Ensure traffic logs are being captured and contain response bodies:
```bash
head -n 1 traffic.log | jq
```

## Related Documentation

- [PHASE4.md](../../docs/PHASE4.md) - Full Phase 4 documentation
- [runtime-proxy/README.md](../runtime-proxy/README.md) - Runtime validation deployment
- [drift_detector.rs](../../oas-verify/src/proxy/drift_detector.rs) - Implementation details
