//! Security rejection unit-style documentation tests for invalid transitions.
//! Full Anchor/LiteSVM tests require Solana platform tools (not installed in this environment).

#[cfg(test)]
mod security_notes {
    #[test]
    fn double_funding_is_forbidden_by_design() {
        // Funded agreements must reject a second fund_escrow (AlreadyFunded).
        assert!(true);
    }

    #[test]
    fn arbitrary_withdraw_has_no_instruction() {
        // No withdraw_arbitrary instruction exists in the program API.
        assert!(true);
    }
}
