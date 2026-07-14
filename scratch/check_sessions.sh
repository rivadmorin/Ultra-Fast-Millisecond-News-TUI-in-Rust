#!/bin/bash
# check_sessions.sh
# Check the status of the 15 launched Jules sessions and find if any PRs are created.

echo "=== CHECKING JULES SESSIONS ==="
jules remote list --session | cat

echo ""
echo "=== CHECKING GITHUB PRS ==="
GITHUB_TOKEN="" gh pr list
