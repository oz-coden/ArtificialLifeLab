# Temporary cloud execution

Cloud resources are disposable; verified outputs are durable.

- Use a dedicated experiment project, explicitly selected in every cloud operation. Never target an existing personal infrastructure project.
- Preflight: verify billing linkage, budget guard notification delivery, quota, current prices, maximum runtime and estimated total cost. A budget is not a hard cap.
- Provision only labeled experiment resources. Set a VM runtime limit with deletion at expiry where supported. Keep enough time for export; expiry is a last-resort safety mechanism.
- Run a pinned source revision and record parameters, seed, compiler version and model version.
- Export outputs outside GCP and verify SHA-256 checksums and completeness before deleting the original data. Failed export must not silently count as success.
- Delete experiment VMs, disks, snapshots, addresses, buckets and other chargeable resources; audit residual resources after each run.
- After all experiments, delete the experiment budget, unlink billing and remove dedicated experiment and monitoring projects, with monitoring removed last. Never remove unrelated budgets or projects.
- Verify delayed billing entries after cleanup. A project deletion does not erase charges already incurred.

No cloud provisioning or cleanup command is implemented in this baseline. Any destructive automation must validate project identity, scope and export status.
