import { defineConfig, type OxlintConfig } from "oxlint";
import tailwindcss from "oxlint-tailwindcss/config";

const config: OxlintConfig = {
  extends: [tailwindcss()],
  plugins: ["typescript", "react"],
  jsPlugins: [{ name: "mobx", specifier: "eslint-plugin-mobx" }],
  options: {
    typeAware: true,
    maxWarnings: 0,
  },
  settings: {
    tailwindcss: {
      entryPoint: [{ files: "**", use: "./src/index.css" }],
    },
  },

  rules: {
    "no-var": "error",
    "no-unused-vars": "warn",
    "import/no-cycle": "error",
    "no-restricted-imports": [
      "error",
      {
        paths: [
          {
            name: "react",
            importNames: [
              "useState",
              "useEffect",
              "useLayoutEffect",
              "useReducer",
            ],
            message: "use mobx instead",
            allowTypeImports: true,
          },
          {
            name: "mobx",
            importNames: ["makeAutoObservable", "makeObservable"],
            message: "use mobx decorators instead",
          },
        ],
      },
    ],

    "react/display-name": "error",
    "react/jsx-no-comment-textnodes": "error",
    "react/jsx-no-target-blank": "error",
    "react/no-unescaped-entities": "error",
    "react/no-unknown-property": "error",
    "react/rules-of-hooks": "error",
    "react/unsupported-syntax": "error",
    "typescript/ban-ts-comment": "error",
    "typescript/no-empty-object-type": "error",
    "typescript/no-explicit-any": "error",
    "typescript/no-misused-promises": "error",
    "typescript/no-namespace": "error",
    "typescript/no-require-imports": "error",
    "typescript/no-unnecessary-type-assertion": "error",
    "typescript/no-unnecessary-type-constraint": "error",
    "typescript/no-unsafe-argument": "error",
    "typescript/no-unsafe-assignment": "error",
    "typescript/no-unsafe-call": "error",
    "typescript/no-unsafe-enum-comparison": "error",
    "typescript/no-unsafe-function-type": "error",
    "typescript/no-unsafe-member-access": "error",
    "typescript/no-unsafe-return": "error",
    "typescript/only-throw-error": "error",
    "typescript/unbound-method": "error",
    "typescript/prefer-promise-reject-errors": "error",
    "typescript/require-await": "error",
    "typescript/restrict-plus-operands": "error",
    "typescript/consistent-type-assertions": [
      "error",
      {
        assertionStyle: "never",
      },
    ],
    "mobx/exhaustive-make-observable": ["error"],
    "tailwindcss/enforce-sort-order": "off",
    "tailwindcss/no-hardcoded-colors": "error",
    "tailwindcss/no-unknown-classes": ["error"],
    "tailwindcss/prefer-scale-token": "error",
    "tailwindcss/no-arbitrary-value": ["error"],
  },
};

export default defineConfig(config);
