# Workflow

## Roles

| Role | Who | Does | Does not |
|---|---|---|---|
| Person | You | Decides, checks visually, commits, merges | |
| Architect | Claude | Writes tasks, reviews plans and code | Write the implementation |
| Implementer | Codex | Writes the plan, the code and the tests | Change what the task asks for |
| Assistant | Any | Updates the roadmap, drafts prompts | Change code |

## One task, step by step

1. **Person** creates a branch and sets the task to `IN PROGRESS` in
   `roadmap.md` (or asks the assistant to).
2. **Implementer** reads the task and fills in "Plan".
3. **Architect** fills in "Plan review": `GO`, or `CHANGES` with a list.
   Repeat steps 2 and 3 until `GO`.
4. **Implementer** builds it, runs the checks and fills in "Result".
5. **Architect** reads the actual code changes and fills in "Review": `GO` or
   `CHANGES`. It runs the checks itself and does not trust "Result".
6. **Person** runs the example, looks at it, and commits.
7. **Assistant** sets the task to `DONE` before that commit.

Skip steps 2 and 3 for small tasks. The task file says so.

If the same problem comes back twice, stop. The person and the architect talk
it through before anyone writes more code.

## Branches and commits

- `main` is a clean copy of GPUI. Never commit to it.
- `glass/0.3` is our main branch.
- One branch per task, from `glass/0.3`, named like `stage-1/task-1.1`.
- Merge with a pull request. **Check that the base is `iEL3ssaR/gpui` and
  `glass/0.3`**, because GitHub suggests the official repository.
- Use "Squash and merge", so each task is one commit. That makes moving to a
  newer GPUI much easier.
- Start commit messages with `glass:`, such as `glass: compare screenshots`.

```powershell
git switch glass/0.3
git pull
git switch -c stage-1/task-1.1
```

## Prompts to start with

Replace the task number.

**Architect, reviewing a plan**

> You are the architect in this repository. Read glass/AGENTS.md and
> glass/docs/workflow.md. Review the Plan in glass/stages/stage-1/task-1.1.md
> against the task and the source code. Write your verdict under "Plan review".
> Do not change any other file.

**Implementer, planning**

> You are the implementer in this repository. Read glass/AGENTS.md and
> glass/docs/workflow.md. Read glass/stages/stage-1/task-1.1.md and the code it
> mentions. Write your plan under "Plan". Do not write code yet.

**Implementer, building**

> The plan review in glass/stages/stage-1/task-1.1.md says GO. Implement it,
> run the checks under "Done when", and write what you ran under "Result".

**Architect, reviewing code**

> You are the architect in this repository. Review the uncommitted changes for
> glass/stages/stage-1/task-1.1.md. Read the diff, run the checks yourself, and
> write your verdict under "Review". Do not fix anything.

**Architect, writing the next stage**

> You are the architect in this repository. Read glass/roadmap.md,
> glass/docs/architecture.md and the Results of the last stage. Write the README
> and task files for stage 2, using glass/stages/task-template.md. Read the
> source code so each task names real files. Three to six tasks, each small
> enough to review in one sitting.

**Assistant**

> You are the assistant in this repository. Read glass/AGENTS.md. You only edit
> Markdown files. Set task 1.1 to DONE in glass/roadmap.md.
