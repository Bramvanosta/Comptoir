# 02 Server, database and deployment

One Node server with PostgreSQL in Docker, delivered as a Docker image published on GitHub; where it runs is decided later (Q-202 to Q-205, and Bram's call of 2026-11-30 that supersedes Q-201).

Milestone: M0, foundations.

## Notes

Each library (HTTP framework, ORM) is chosen under the dependency rule of CLAUDE.md and presented in the PR that adds it.

The tickets that wait for the hosting to be decided, only titled, as a list that no rule reads. Their milestone is set then:

- **Deployment.** The image run where Bram decides, with its address, HTTPS and its secrets; a live check that the deployed version answers after each merge, which then returns to the definition of done.
- **Daily backups and restore.** A daily encrypted export of the database off the server, kept thirty days, behind a storage port with its fake and its contract suite; a restore command and its trial at every milestone acceptance (Q-510, Q-605).

The development PostgreSQL crashed once, on 2026-11-30 in the late evening (UTC), while four contract suites ran at once on it: a backend exited with code 2 and the server recovered by itself in about twenty seconds. The cause is not known and the crash was not reproduced. The two leads worth checking first are the shared memory of the container (`shm_size` in `compose.yaml`, which is not set) and the number of connections when many test databases are created at once. Until the cause is known, contract suites are not run several at once on one server.
