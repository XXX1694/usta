# The kit of a project

A project keeps its agents and its skills in the folder `.claude`: an agent is a file, `.claude/agents/<name>.md`, a skill is a folder, `.claude/skills/<name>`, with a `SKILL.md` in it. `Kit::of_project` is the kit of a project, `Kit::library` the one Usta keeps for all of them.

People link such folders: several projects share one folder of skills, or a single skill lives somewhere else and the project has a link to it.

What `Kit::remove` promises:

- Nothing outside the project is ever deleted. When a folder on the way to the agent or the skill leads out of the project, nothing is removed and the answer is `ProjectError::LeadsOutside`.
- An agent or a skill that is a link itself belongs to the project as a link: the link goes, what it points to stays as it is.
- A link that stays inside the project is as good as a folder.
- To remove what is not there is no error.
