import type { Config } from "prettier";

const config: Config = {
  singleQuote: false,
  semi: true,
  trailingComma: "all",
  plugins: ["prettier-plugin-tailwindcss"],

  tailwindStylesheet: "./src/index.css",
  tailwindFunctions: ["cn", "cva"],
};

export default config;
