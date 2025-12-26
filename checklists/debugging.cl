# Mindset & Readiness
- Are you relaxed?
- Is the bug reproducible?

# Problem Definition
- Do you understand what the software is supposed to do in this scenario?
- Have you clearly defined the observed vs. expected behavior?

# Environment & Reproduction
- Can you reproduce the bug in a minimal environment (local, test, or sandbox)?
- Have you identified the exact inputs or conditions that trigger the bug?

# History & Change Analysis
- Did this code work correctly before?
- Have you checked recent changes (code, config, dependencies, environment)?

# Signals & Evidence
- Have you read the error messages or logs carefully, without assumptions?
- Have you enabled sufficient logging or debugging output?

# Isolation & Inspection
- Can you narrow the problem down to a specific module, function, or line of code?
- Have you verified your assumptions about data types, values, and state?
- Have you checked for off-by-one errors, nulls, race conditions, or edge cases?

# External Dependencies
- Have you ruled out external causes (APIs, network, database, permissions)?

# Deep Debugging
- Have you tried to reproduce the bug step-by-step with a debugger or breakpoints?
- Have you searched for similar known issues or documentation references?

# Fix Strategy
- Have you written or updated a test that fails because of this bug?
- Does your proposed fix address the root cause rather than the symptom?
- Does the fix avoid breaking existing functionality?

# Verification & Cleanup
- Have you run all relevant tests after applying the fix?
- Is the bug no longer reproducible after the fix?
- Have you removed temporary debug code or logs?
- Have you documented the cause and fix for future reference?
