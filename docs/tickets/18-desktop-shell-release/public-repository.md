# Going live in the public repository

The steps that put Comptoir in https://github.com/Bramvanosta/Comptoir, in order, each marked with who takes it ([`../../decisions.md`](../../decisions.md), "The public repository", 2026-12-03). The settings follow Ranch's.

## Done

1. **Claude**: the repository `Bramvanosta/Comptoir`, public and empty (no README, no licence, no `.gitignore`).
2. **Claude**: its settings: wiki and projects off; squash merge only, the commit titled as the pull request with a blank message; the branch of a pull request deleted once merged. As a command, for the record:

   ```sh
   gh api --method PATCH repos/Bramvanosta/Comptoir \
     -F has_wiki=false -F has_projects=false \
     -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
     -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=BLANK \
     -F delete_branch_on_merge=true
   ```

3. **Claude**: the environment `release`, its deployments limited to the tags `v*` and to nothing else, so that only a version tag reaches its secrets:

   ```sh
   gh api --method PUT repos/Bramvanosta/Comptoir/environments/release --input - <<'EOF'
   { "deployment_branch_policy": { "protected_branches": false, "custom_branch_policies": true } }
   EOF
   gh api --method POST repos/Bramvanosta/Comptoir/environments/release/deployment-branch-policies \
     -f name='v*' -f type=tag
   ```

## To do

4. **Claude**: the first commit, the whole tree of the old repository but `framing/`, pushed to `main`. It is the only push to `main` outside a pull request.
5. **Claude**: the two rulesets, right after that push. `integration_id` 15368 is GitHub Actions; the actor 5 of type `RepositoryRole` is the admin role, which may bypass them.

   "Main", on the default branch: no deletion, no force push, a pull request with no approval required, merged by squash, and the three jobs of `ci.yml` passing.

   ```sh
   gh api --method POST repos/Bramvanosta/Comptoir/rulesets --input - <<'EOF'
   {
     "name": "Main",
     "target": "branch",
     "enforcement": "active",
     "conditions": { "ref_name": { "include": ["~DEFAULT_BRANCH"], "exclude": [] } },
     "bypass_actors": [{ "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" }],
     "rules": [
       { "type": "deletion" },
       { "type": "non_fast_forward" },
       {
         "type": "pull_request",
         "parameters": {
           "required_approving_review_count": 0,
           "dismiss_stale_reviews_on_push": false,
           "require_code_owner_review": false,
           "require_last_push_approval": false,
           "required_review_thread_resolution": false,
           "allowed_merge_methods": ["squash"]
         }
       },
       {
         "type": "required_status_checks",
         "parameters": {
           "strict_required_status_checks_policy": false,
           "do_not_enforce_on_create": false,
           "required_status_checks": [
             { "context": "check", "integration_id": 15368 },
             { "context": "component", "integration_id": 15368 },
             { "context": "desktop", "integration_id": 15368 }
           ]
         }
       }
     ]
   }
   EOF
   ```

   "Release", on the tags `v*`: no creation, update or deletion of a version tag but by the admin role.

   ```sh
   gh api --method POST repos/Bramvanosta/Comptoir/rulesets --input - <<'EOF'
   {
     "name": "Release",
     "target": "tag",
     "enforcement": "active",
     "conditions": { "ref_name": { "include": ["refs/tags/v*"], "exclude": [] } },
     "bypass_actors": [{ "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" }],
     "rules": [{ "type": "creation" }, { "type": "update" }, { "type": "deletion" }]
   }
   EOF
   ```

6. **Claude**: the local checkout. The folder of the new repository becomes the working copy of every session; the folder of the old one is no longer worked in.
7. **Bram**: the secrets of the environment `release`, when the release tickets ask for them, each with `gh secret set <name> --env release --repo Bramvanosta/Comptoir`, never as a secret of the repository. Each set is all or nothing.
   - Apple (CPT-18.6): `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`, `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_P8`: the Developer ID Application certificate and the App Store Connect API key.
   - Updater (CPT-18.7): `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
8. **Bram**: the first tag, `v0.1.0-rc.1`, once the release workflow is merged (CPT-18.5 to CPT-18.7), as CPT-18.6 says.

## Later, with no date

- **Bram**: archives `Bram-van-Osta/Comptoir`, which keeps the history and `framing/`. It is not a step before going live.
