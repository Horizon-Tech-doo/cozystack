# Horizon

Custom multi-tenant control plane on top of Cozystack (this repo = our Cozystack fork/monorepo).
Long-term: rewrite Cozystack into a Rust platform; build all images ourselves to ghcr.io/horizon-tech-doo.

Subtrees:
- `control-plane/` — Rust (Axum) API + reconciler: identity → Cozystack tenants/projects + RBAC (sub-project #1)
- `dashboard/` — TanStack SPA (sub-project #2)
- `charts/` — Keycloak realm, per-claim ClusterRoles, deploy manifests

Design + plan: see the cozystack-cluster repo's docs/superpowers/{specs,plans}/2026-06-02-*identity-tenancy*.
