// What the shell offers panes and screens without them touching the transport.
import { createContext, useContext } from "react";

import { toClipboard, type Copied } from "../lib/notice";
import type { BoardEvent, ClientFrame } from "../store/types";

export interface BoardApi {
  send(frame: ClientFrame): void;
  /** Copy to the clipboard: resolves to whether the clipboard took the text. Say
   * "copied" through `whenCopied` (lib/notice), never before the answer. */
  copy(text: string): Copied;
  /** The events of one turn, from the server. */
  history(turn: number, sub?: string): Promise<BoardEvent[]>;
}

export const BoardContext = createContext<BoardApi>({
  send: () => {},
  copy: toClipboard,
  history: async () => [],
});

export const useBoardApi = (): BoardApi => useContext(BoardContext);
