// Flat config (ESLint 9 and later). No plugin and no package import: only core rules.
export default [
  {
    files: ["dist/**/*.js"],
    languageOptions: {
      ecmaVersion: 2019,
      sourceType: "module",
      globals: {
        globalThis: "readonly",
        console: "readonly",
        Buffer: "readonly",
        process: "readonly",
        CustomFunctions: "readonly",
        Excel: "readonly",
        OfficeRuntime: "readonly",
        Office: "readonly",
      },
    },
    rules: {
      eqeqeq: "error",
      "no-undef": "error",
      "no-unused-vars": ["error", { args: "after-used" }],
      "no-var": "off",
    },
  },
];
