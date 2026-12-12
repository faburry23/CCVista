import js from "@eslint/js";
import tseslint from "typescript-eslint";
import reactHooks from "eslint-plugin-react-hooks";

export default tseslint.config(
  { ignores: ["dist", "src-tauri"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  reactHooks.configs.flat.recommended,
  {
    // The board does not use the React Compiler. These two rules enforce its contract
    // and forbid two patterns the board uses on purpose and its tests cover: the latest
    // value kept in a ref during render (`latest.current = x`), and state synced from an
    // external store or timer inside an effect. rules-of-hooks and exhaustive-deps stay on.
    rules: {
      "react-hooks/refs": "off",
      "react-hooks/set-state-in-effect": "off",
    },
  },
);
