#!/bin/bash
# apply_completed.sh
# Check for completed Jules sessions and apply their patches semantically, verifying and committing each.

source .jules-companion/.env

if [ -z "$JULES_API_KEY" ]; then
  echo "Error: JULES_API_KEY not found in .jules-companion/.env"
  exit 1
fi

APPLIED_FILE="scratch/applied_sessions.txt"
touch "$APPLIED_FILE"

echo "=== CHECKING FOR COMPLETED SESSIONS ==="

# Get session list from CLI status output to get exact Status field
SESSIONS_LIST=$(jules remote list --session | cat)

echo "$SESSIONS_LIST" | while read -r line; do
  if [[ "$line" =~ "ID" || -z "$line" ]]; then
    continue
  fi
  
  SESS_ID=$(echo "$line" | awk '{print $1}')
  
  # Validate SESS_ID
  if [[ ! "$SESS_ID" =~ ^[0-9]+$ ]]; then
    continue
  fi
  
  # Check if already applied
  if grep -q "$SESS_ID" "$APPLIED_FILE"; then
    continue
  fi
  
  # Check if status is Completed
  if [[ "$line" =~ "Completed" ]]; then
    echo "------------------------------------------------"
    echo "Found completed session: $SESS_ID"
    
    # Download patch
    jules remote pull --session "$SESS_ID" > scratch/patch.diff
    
    if [ ! -s scratch/patch.diff ]; then
      echo "Failed to pull patch (file empty) for session $SESS_ID."
      rm -f scratch/patch.diff
      continue
    fi
    
    echo "Applying patch semantically using semantic_merge.py..."
    python3 scratch/semantic_merge.py scratch/patch.diff
    
    if [ $? -eq 0 ]; then
      # Handle innovator.md additions
      if grep -q "diff --git a/.jules/innovator.md" scratch/patch.diff; then
        echo "Appending innovator.md journal entry..."
        mkdir -p .jules
        touch .jules/innovator.md
        # Extract only lines starting with "+" under the innovator.md diff block
        # (excluding +++ lines)
        awk '/^\+\+\+ b\/\.jules\/innovator.md/{flag=1;next}/^diff --git/{flag=0}flag' scratch/patch.diff | grep "^+[^+]" | cut -c 2- >> .jules/innovator.md
      fi
      
      echo "Verifying compilation with cargo check..."
      /home/toor/.local/bin/rtk cargo check
      
      if [ $? -eq 0 ]; then
        echo "Verification passed. Committing changes..."
        git add src/sources.rs
        if [ -f .jules/innovator.md ]; then
          git add .jules/innovator.md
        fi
        git commit -m "feat: apply jules session $SESS_ID"
        
        echo "$SESS_ID" >> "$APPLIED_FILE"
        echo "Successfully integrated session $SESS_ID."
      else
        echo "Verification FAILED. Reverting changes..."
        git checkout src/sources.rs
        echo "Reverted session $SESS_ID."
      fi
    else
      echo "Semantic merge failed for session $SESS_ID."
    fi
    
    rm -f scratch/patch.diff
  fi
done
