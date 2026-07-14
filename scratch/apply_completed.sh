#!/bin/bash
# apply_completed.sh
# Check for completed Jules sessions and apply their patches using git merge, verifying and committing each.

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
    
    # Download patch to scratch directory (so it doesn't block checkout)
    jules remote pull --session "$SESS_ID" > scratch/patch.diff
    
    if [ ! -s scratch/patch.diff ]; then
      echo "Failed to pull patch (file empty) for session $SESS_ID."
      rm -f scratch/patch.diff
      continue
    fi
    
    echo "Creating temporary branch to apply patch..."
    # Create temp branch based on base commit 384d5fa7ac33593212ee4ddd417b10956e0ed3a1
    git checkout -b "temp-sess-$SESS_ID" 384d5fa7ac33593212ee4ddd417b10956e0ed3a1
    
    # Apply patch cleanly on base commit
    git apply scratch/patch.diff
    
    if [ $? -eq 0 ]; then
      echo "Staging only modified files (avoiding untracked scratch files)..."
      git add src/sources.rs
      if git status --porcelain | grep -q "innovator.md"; then
        git add .jules/innovator.md
      fi
      
      git commit -m "temp commit for session $SESS_ID"
      
      # Switch back to main
      git checkout main
      
      echo "Merging changes into main..."
      # Merge using git's automatic engine.
      # If conflicts occur, we abort and report so we can handle manually.
      git merge "temp-sess-$SESS_ID" -m "feat: merge jules session $SESS_ID"
      
      if [ $? -eq 0 ]; then
        echo "Merge succeeded! Verifying compilation..."
        /home/toor/.local/bin/rtk cargo check
        
        if [ $? -eq 0 ]; then
          echo "$SESS_ID" >> "$APPLIED_FILE"
          echo "Successfully integrated session $SESS_ID."
        else
          echo "Verification FAILED. Reverting merge..."
          git reset --hard HEAD~1
        fi
      else
        echo "Merge CONFLICT detected. Aborting merge..."
        git merge --abort
        echo "Please resolve conflicts manually for session $SESS_ID."
      fi
    else
      echo "Failed to apply patch on base commit for session $SESS_ID."
      git checkout main
    fi
    
    # Clean up temp branch
    git branch -D "temp-sess-$SESS_ID" 2>/dev/null
    rm -f scratch/patch.diff
  fi
done
