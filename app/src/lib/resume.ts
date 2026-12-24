// "Copy resume command" (owner's note 35): the line that resumes an ended session in a
// Terminal. CCVista only copies it; it never runs `claude` (CLAUDE.md, SECURITY.md).
import { notify, whenCopied, type Copied } from "./notice";

/** `cd '<cwd>' && claude --resume <id>`: `--resume` finds a session only from its own
 * folder, so the line goes there first. The folder is in single quotes, which a POSIX shell
 * takes literally, a `'` in it written `'\''`: in double quotes, `$(…)`, a backtick or a `\`
 * in a folder's name would run or break when the line is pasted (CodeQL, 2026-12-12). The id
 * goes in only when it looks like one (letters, digits, `-`); otherwise `--resume` alone,
 * which asks. */
export function resumeCommand(cwd: string, id: string): string {
  const folder = `'${cwd.replace(/'/g, "'\\''")}'`;
  const session = /^[A-Za-z0-9-]+$/.test(id) ? ` ${id}` : "";
  return `cd ${folder} && claude --resume${session}`;
}

/** Copy the resume command with the board's copy, and say so once it is copied. */
export function copyResume(
  cwd: string,
  id: string,
  copy: (text: string) => Copied,
): void {
  whenCopied(copy(resumeCommand(cwd, id)), () =>
    notify("resume command copied"),
  );
}
