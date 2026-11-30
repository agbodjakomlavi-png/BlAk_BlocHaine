#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

/// Admin infrastructure panel — statuses only, never secrets.
#[component]
pub fn InfrastructureAdmin() -> Element {
    rsx! {
        PageTitle {
            title: "Infrastructure",
            subtitle: "Neon, Upstash, Supabase, and update status (no secrets displayed)."
        }
        section {
            style: "display: grid; gap: 1.25rem;",
            article {
                h2 { "NEON" }
                ul {
                    li { "PostgreSQL: see GET /health/dependencies → neon_postgres" }
                    li { "Database: Sollana (expected)" }
                    li { "Endpoint hint: ep-solitary-flower-be8s5gwg" }
                    li { "Object Storage: CONFIGURATION_REQUIRED until authorized" }
                }
            }
            article {
                h2 { "UPSTASH" }
                ul {
                    li { "Redis host: sincere-turtle-41507.upstash.io" }
                    li { "Plan: free (auto_upgrade=false)" }
                    li { "Role: cache/session/rate-limit only" }
                    li { "Fallback rate-limit: FAIL_CLOSED" }
                }
            }
            article {
                h2 { "SUPABASE" }
                ul {
                    li { "SUPABASE_ENABLED=false" }
                    li { "Project URL configured; DB password pending" }
                    li { "No financial dual-write" }
                }
            }
            article {
                h2 { "APPLICATION" }
                ul {
                    li { "Version: see GET /version" }
                    li { "Update Manager: enabled in development" }
                    li { "Backups: CONFIGURATION_REQUIRED until verified dump exists" }
                    li { "Solana: Devnet only" }
                }
            }
            p {
                style: "opacity: 0.75; font-size: 0.9rem;",
                "Administrative mutating actions require strict authorization and are not exposed in this panel."
            }
        }
    }
}
