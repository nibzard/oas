# Phase 3 Success Metrics

**Version:** 0.1
**Date:** 2026-01-06
**Status:** Draft

## Overview

This document defines success metrics for Phase 3 of oas-verify, covering attestations, SBOM generation, policy enforcement, and enterprise features. Metrics are organized by adoption, technical, security, and business outcomes.

## Metric Categories

### 1. Adoption Metrics

### 1.1 Attestation Adoption Rate

**Definition**: Percentage of validated specs that have attestations

**Measurement**:
```bash
# Count total validations in period
# Count validations with --sign flag
# Adoption = (signatures / total) * 100
```

**Targets**:
- **Month 1**: 10% of specs signed
- **Month 3**: 30% of specs signed
- **Month 6**: 50% of specs signed
- **Month 12**: 70% of specs signed

**Data source**: Audit logs (when enabled), CI/CD pipeline counts

**Success indicator**: Steady month-over-month growth

### 1.2 Enterprise Customer Count

**Definition**: Number of organizations using enterprise features (OPA, audit logs, RBAC)

**Measurement**:
- Count unique orgs using `--opa-policy` flag
- Count unique orgs using `--audit-log` flag
- Count unique orgs with paid licenses (if applicable)

**Targets**:
- **Month 1**: 1 pilot customer
- **Month 3**: 5 enterprise customers
- **Month 6**: 15 enterprise customers
- **Month 12**: 50 enterprise customers

**Data source**: License management, support contracts, telemetry (opt-in)

**Success indicator**: Converting OSS users to enterprise

### 1.3 Policy Gate Usage

**Definition**: Number of organizations enforcing policies via signature gates or OPA

**Measurement**:
- Count unique repos with `--require-signature` in CI
- Count unique repos with `--opa-policy` in CI
- Count policy files in public repos (GitHub code search)

**Targets**:
- **Month 1**: 5 repos with signature gates
- **Month 3**: 25 repos with policies
- **Month 6**: 100 repos with policies
- **Month 12**: 500 repos with policies

**Data source**: GitHub code search, CI/CD workflow analysis

**Success indicator**: Policy adoption correlates with team size

### 1.4 GitHub Action Usage

**Definition**: Number of repos using oas-verify GitHub Action with attestations

**Measurement**:
- Count workflow runs with `require-signature: true`
- Count workflow runs with attestation verification

**Targets**:
- **Month 1**: 10 workflow runs/week
- **Month 3**: 100 workflow runs/week
- **Month 6**: 500 workflow runs/week
- **Month 12**: 2,000 workflow runs/week

**Data source**: GitHub Actions analytics (if available)

**Success indicator**: Viral adoption through CI/CD templates

---

## 2. Technical Metrics

### 2.1 Validation Performance

**Definition**: Latency of validation pipeline with attestations

**Measurement**:
```bash
# Baseline (v0.2): ~40ms
# With signing (v0.3): ~45ms
# With OPA (v0.3): ~55ms
# Target: <100ms for full pipeline
```

**Targets**:
- **Median**: <50ms
- **p95**: <100ms
- **p99**: <200ms

**Data source**: Benchmarks, CI/CD logs, audit logs

**Success indicator**: No significant regression from v0.2

### 2.2 Attestation Verification Success Rate

**Definition**: Percentage of attestation verifications that succeed

**Measurement**:
```bash
# Count successful verifications
# Count failed verifications (invalid sig, expired key, etc.)
# Success rate = (successful / total) * 100
```

**Targets**:
- **Overall**: >95%
- **OSS repos**: >98%
- **Enterprise**: >99%

**Data source**: Audit logs, CI/CD failures

**Success indicator**: High success rate indicates usable tooling

### 2.3 Policy Evaluation Performance

**Definition**: Latency of OPA policy evaluation

**Measurement**:
- Time from policy load to decision
- Excluding validation time

**Targets**:
- **Simple policies**: <5ms
- **Complex policies**: <20ms
- **Timeout threshold**: 5s (configurable)

**Data source**: Audit logs, benchmarks

**Success indicator**: Policies don't significantly slow validation

### 2.4 Key Rotation Frequency

**Definition**: Percentage of signing keys rotated annually

**Measurement**:
```yaml
# From audit logs:
# Count unique key fingerprints
# Count keys older than 365 days still in use
# Rotation rate = (rotated / total) * 100
```

**Targets**:
- **Month 1**: Baseline (0%)
- **Month 6**: 10% of keys rotated
- **Month 12**: 50% of keys rotated

**Data source**: Audit logs, key fingerprints

**Success indicator**: Regular key rotation indicates security maturity

---

## 3. Security Metrics

### 3.1 Signature Verification Rate in CI

**Definition**: Percentage of CI runs that verify attestations

**Measurement**:
- Count CI runs with `--require-signature`
- Count total CI runs
- Verification rate = (verifying / total) * 100

**Targets**:
- **Main branch**: >80%
- **Production deployments**: >95%
- **Feature branches**: >20%

**Data source**: CI/CD workflow analysis

**Success indicator**: Production deployments require signatures

### 3.2 Audit Log Integrity Checks

**Definition**: Frequency of audit log integrity verification

**Measurement**:
- Count executions of `oas-verify audit-log --verify-integrity`
- Count orgs with integrity checks in cron jobs

**Targets**:
- **Month 1**: Documentation available
- **Month 3**: 10% of audit logs verified weekly
- **Month 6**: 30% of audit logs verified weekly
- **Month 12**: 50% of audit logs verified weekly

**Data source**: Survey, telemetry (opt-in)

**Success indicator**: Regular integrity checks indicate compliance use

### 3.3 Key Compromise Incidents

**Definition**: Number of reported private key compromises

**Measurement**:
- Count security reports of key leaks
- Count revocation events in policies

**Targets**:
- **Target**: 0 incidents (ideal)
- **Acceptable**: <1 incident per 1000 keys/year

**Data source**: Security reports, policy revocations

**Success indicator**: Low incident rate

### 3.4 Rekor Integration Adoption

**Definition**: Percentage of attestations uploaded to Rekor

**Measurement**:
- Count attestations with Rekor inclusion proofs
- Count total attestations created
- Adoption = (with Rekor / total) * 100

**Targets**:
- **Month 1**: Documentation available
- **Month 6**: 10% of attestations in Rekor
- **Month 12**: 30% of attestations in Rekor

**Data source**: Rekor log queries, telemetry

**Success indicator**: Optional feature with steady adoption

---

## 4. Community Metrics

### 4.1 RFC Engagement

**Definition**: Community participation in Phase 3 RFC discussions

**Measurement**:
- Count comments on Phase 3 RFCs
- Count unique commenters
- Count PR proposals for RFC improvements

**Targets**:
- **RFC-Attestations**: 20+ comments
- **RFC-OPA**: 15+ comments
- **RFC-Audit-Logs**: 15+ comments

**Data source**: GitHub discussions, PRs

**Success indicator**: Active community feedback

### 4.2 Documentation Quality

**Definition**: Usability of Phase 3 documentation

**Measurement**:
- PHASE3.md page views (if hosted)
- Time on page (engagement metric)
- GitHub issues asking questions already covered in docs

**Targets**:
- **Month 1**: Complete docs published
- **Month 3**: <10 basic questions/issues
- **Month 6**: <5 basic questions/issues

**Data source**: GitHub issues, analytics (if available)

**Success indicator**: Self-service documentation

### 4.3 Example Contributions

**Definition**: Community-submitted example policies and configurations

**Measurement**:
- Count submitted example policies (Rego)
- Count submitted signature policy templates
- Count submitted CI/CD workflow templates

**Targets**:
- **Month 1**: 3 example policies (team-maintained)
- **Month 3**: 10 community contributions
- **Month 6**: 25 community contributions

**Data source**: GitHub PRs, examples directory

**Success indicator**: Community expanding ecosystem

### 4.4 Integrations

**Definition**: Third-party tools integrating with oas-verify attestations

**Measurement**:
- Count tools verifying oas-verify attestations
- Count platforms supporting oas-verify policy enforcement

**Targets**:
- **Month 1**: Documentation for integration
- **Month 6**: 3 third-party integrations
- **Month 12**: 10 third-party integrations

**Data source**: GitHub issues, ecosystem survey

**Success indicator**: Growing ecosystem

---

## 5. Business Metrics

### 5.1 Conversion Rate: OSS → Enterprise

**Definition**: Percentage of OSS users upgrading to enterprise

**Measurement**:
- Count unique OSS users (downloads, GitHub stars)
- Count enterprise customers (licenses, support contracts)
- Conversion = (enterprise / OSS) * 100

**Targets**:
- **Month 1**: 1 pilot (0.1%)
- **Month 6**: 10 customers (1%)
- **Month 12**: 50 customers (2-3%)

**Data source**: Download stats, license management

**Success indicator**: Sustainable open-core model

### 5.2 Retention Rate

**Definition**: Percentage of enterprise customers renewing

**Measurement**:
- Count customers at start of period
- Count customers renewing
- Retention = (renewing / total) * 100

**Targets**:
- **Month 6**: >80% renewal
- **Month 12**: >90% renewal

**Data source**: License renewals, support contracts

**Success indicator**: Product-market fit

### 5.3 Support Ticket Volume

**Definition**: Number of support tickets per enterprise customer

**Measurement**:
- Count support tickets
- Count enterprise customers
- Tickets per customer = (tickets / customers)

**Targets**:
- **Month 1**: <5 tickets/customer
- **Month 6**: <2 tickets/customer
- **Month 12**: <1 ticket/customer

**Data source**: Support ticket system

**Success indicator**: Improving documentation and usability

### 5.4 GitHub Stars Growth

**Definition**: Project visibility through GitHub stars

**Measurement**:
- Count GitHub stars
- Calculate growth rate

**Targets**:
- **Month 1**: +10 stars
- **Month 6**: +100 stars
- **Month 12**: +500 stars

**Data source**: GitHub API

**Success indicator**: Growing community awareness

---

## 6. Compliance Metrics

### 6.1 SOC 2 Readiness

**Definition**: Percentage of SOC 2 controls addressed

**Measurement**:
- Audit logging: ✅ Implemented
- Access control: ✅ Implemented (RBAC)
- Change management: ✅ Implemented (attestations)
- Incident response: 🔄 Documentation

**Targets**:
- **Month 1**: 50% of controls addressed
- **Month 6**: 80% of controls addressed
- **Month 12**: 100% of controls addressed

**Data source**: Compliance audit

**Success indicator**: Enterprise-ready security posture

### 6.2 Audit Log Retention

**Definition**: Percentage of orgs meeting retention requirements

**Measurement**:
- Count orgs with 90+ day retention
- Count orgs with 1+ year retention

**Targets**:
- **90-day retention**: >50% of enterprise
- **1-year retention**: >20% of enterprise

**Data source**: Survey, telemetry

**Success indicator**: Meeting compliance requirements

### 6.3 Policy Coverage

**Definition**: Percentage of validation events covered by policies

**Measurement**:
```yaml
# From audit logs:
# Count events with policy_evaluation
# Count total validation events
# Coverage = (with policy / total) * 100
```

**Targets**:
- **Enterprise**: >80% of validations with policy
- **OSS**: >20% of validations with policy

**Data source**: Audit logs

**Success indicator**: Policies used consistently

---

## 7. Quality Metrics

### 7.1 Test Coverage

**Definition**: Percentage of Phase 3 code covered by tests

**Measurement**:
```bash
cargo tarpisn --workspace  # For Rust code coverage
```

**Targets**:
- **Attestation module**: >90% coverage
- **Policy module**: >85% coverage
- **Audit log module**: >90% coverage
- **Overall**: >85% coverage

**Data source**: Test coverage reports

**Success indicator**: High confidence in implementation

### 7.2 Bug Rate

**Definition**: Number of bugs reported per 1000 validations

**Measurement**:
- Count GitHub issues labeled "bug"
- Count total validations (from telemetry)
- Bug rate = (bugs / validations) * 1000

**Targets**:
- **Month 1**: <5 bugs/1000 validations
- **Month 6**: <1 bug/1000 validations
- **Month 12**: <0.5 bugs/1000 validations

**Data source**: GitHub issues, telemetry

**Success indicator**: Maturing codebase

### 7.3 Documentation Completeness

**Definition**: Percentage of documented CLI flags and features

**Measurement**:
- Count documented flags
- Count total flags
- Completeness = (documented / total) * 100

**Targets**:
- **Month 1**: >80% documented
- **Month 6**: >95% documented
- **Month 12**: 100% documented

**Data source**: Documentation review

**Success indicator**: Self-service usability

---

## 8. Benchmark Metrics

### 8.1 Compliance Leaderboard

**Definition**: Number of organizations on oas-verify compliance leaderboard

**Measurement**:
- Count orgs with 100% signed specs
- Count orgs with 100% policy-enforced deployments

**Targets**:
- **Month 3**: Launch leaderboard
- **Month 6**: 10 orgs on leaderboard
- **Month 12**: 50 orgs on leaderboard

**Data source**: Public website (if built)

**Success indicator**: Gamification drives adoption

### 8.2 Torture Suite Coverage

**Definition**: Percentage of Torture Suite testing Phase 3 features

**Measurement**:
- Count Phase 3 test cases
- Count total test cases
- Coverage = (phase3 / total) * 100

**Targets**:
- **Month 1**: 10 Phase 3 test cases
- **Month 6**: 50 Phase 3 test cases
- **Month 12**: 100 Phase 3 test cases

**Data source**: Torture Suite test catalog

**Success indicator**: Comprehensive testing

---

## 9. Data Collection Methods

### 9.1 Opt-in Telemetry

**Proposed**: Optional telemetry for adoption metrics

```bash
# Enable telemetry (opt-in)
oas-verify config --telemetry enable

# What's collected:
- CLI version
- Command executed
- Flags used (no values, just presence)
- Exit code
- Timing data
```

**Privacy**: No file paths, no spec content, no keys

**Opt-out**: Default disabled

### 9.2 Audit Logs (Primary Source)

**Advantages**:
- Already collected for security
- Rich data source
- No additional privacy concerns

**Limitations**:
- Only collected when `--audit-log` enabled
- Requires user consent for analytics

### 9.3 GitHub Analytics

**Sources**:
- GitHub Actions usage
- GitHub stars/forks
- Issue/PR volume
- RFC discussion engagement

**Limitations**:
- Only captures GitHub users
- No visibility into private repos

### 9.4 Survey Data

**Proposed**: Quarterly user survey

**Topics**:
- Satisfaction with Phase 3 features
- Pain points and feature requests
- Compliance requirements
- Willingness to pay for enterprise

**Incentive**: Enter users into raffle for swag

---

## 10. Reporting

### 10.1 Monthly Dashboard

**Public metrics** (GitHub README):
- GitHub stars
- Torture Suite pass rate
- Phase 3 feature highlights

**Private metrics** (team dashboard):
- Adoption rates
- Performance benchmarks
- Bug reports
- Support tickets

### 10.2 Quarterly Review

**Internal review**:
- Progress against targets
- Adjust targets if needed
- Identify blockers

**External communication** (blog post):
- Feature highlights
- Adoption milestones
- Community contributions
- Roadmap updates

### 10.3 Annual Report

**Public transparency report**:
- Year-over-year growth
- Security incidents (if any)
- Community contributions
- Roadmap for next year

---

## 11. Success Criteria Summary

**Phase 3 is successful when:**

1. **Adoption**: 50+ enterprise customers using OPA or audit logs
2. **Usage**: 70% of validated specs have attestations
3. **Performance**: No significant latency regression (<100ms p95)
4. **Security**: 0 critical security incidents
5. **Community**: 100+ community-contributed examples
6. **Retention**: >90% enterprise renewal rate
7. **Compliance**: SOC 2 ready (all controls addressed)
8. **Quality**: >85% test coverage, <1 bug/1000 validations

**Launch criteria (v0.3 release):**
- All Phase 3 deliverables implemented
- Torture Suite v0.3 with Phase 3 test cases
- Documentation complete (PHASE3.md, SECURITY.md)
- 3+ pilot customers providing feedback
- Performance benchmarks meet targets
- Security audit completed (external firm)

---

**Last updated**: 2026-01-06
**Next review**: 2026-04-01 (quarterly)
**Maintainer**: OAS Verify Contributors
