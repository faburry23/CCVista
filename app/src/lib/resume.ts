// "Copy resume command" (owner's note 35): the line that resumes an ended session in a
// Terminal. ccboard only copies it; it never runs `claude` (CLAUDE.md, SECURITY.md).
import { notify } from "./notice";

/** `cd "<cwd>" && claude --resume <id>`: `--resume` finds a session only from its own
 * folder, so the line goes there first. A `"` in the folder is escaped. */
export function resumeCommand(cwd: string, id: string): string {
  return `cd "${cwd.replace(/"/g, '\\"')}" && claude --resume ${id}`;
}

/** Copy the resume command with the board's copy, and say so. */
export function copyResume(
  cwd: string,
  id: string,
  copy: (text: string) => void,
): void {
  copy(resumeCommand(cwd, id));
  notify("resume command copied");
}
