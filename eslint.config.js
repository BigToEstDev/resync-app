import js from "@eslint/js";
import pluginRouter from "@tanstack/eslint-plugin-router";
import prettier from "eslint-config-prettier";
import reactHooks from "eslint-plugin-react-hooks";
import reactRefresh from "eslint-plugin-react-refresh";
import globals from "globals";
import tseslint from "typescript-eslint";

export default tseslint.config(
  // Generated or built - not ours to lint
  { ignores: ["dist", "target", "src-tauri", "crates", "src/routeTree.gen.ts"] },
  {
    files: ["**/*.{ts,tsx}"],
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    languageOptions: {
      ecmaVersion: 2022,
      globals: globals.browser,
    },
    plugins: {
      "react-hooks": reactHooks,
      "react-refresh": reactRefresh,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      "react-refresh/only-export-components": ["warn", { allowConstantExport: true }],
      // A name starting with _ is unused on purpose (inferred type parameters, ignored arguments)
      "@typescript-eslint/no-unused-vars": [
        "error",
        { argsIgnorePattern: "^_", varsIgnorePattern: "^_" },
      ],
    },
  },
  ...pluginRouter.configs["flat/recommended"],
  // Routes export `Route`, a context file its provider and hook, shadcn components their variants -
  // all of them on purpose
  {
    files: ["src/routes/**/*.tsx", "src/components/ui/**/*.tsx", "src/app/**/*Context.tsx"],
    rules: { "react-refresh/only-export-components": "off" },
  },
  // Formatting is prettier's; this turns off the rules that would fight it
  prettier,
);
