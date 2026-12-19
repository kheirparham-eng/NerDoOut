/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        accent: {
          DEFAULT: "#0f766e",   // teal-700 restrained accent
          foreground: "#ffffff",
        },
        muted: {
          DEFAULT: "#f1f5f9",   // slate-100
          foreground: "#334155", // slate-700
        },
        border: "#e2e8f0",      // slate-200 subtle border
        card: "#ffffff",
        "card-foreground": "#0f172a",
        popover: "#ffffff",
        "popover-foreground": "#0f172a",
        primary: {
          DEFAULT: "#0f766e",
          foreground: "#ffffff",
        },
        secondary: {
          DEFAULT: "#f8fafc",
          foreground: "#0f172a",
        },
        destructive: {
          DEFAULT: "#b91c1c",
          foreground: "#ffffff",
        },
      },
      borderRadius: {
        DEFAULT: "6px",
        md: "8px",
        sm: "4px",
        lg: "10px",
      },
      fontFamily: {
        sans: ["Inter", "system-ui", "sans-serif"],
        mono: ["ui-monospace", "SFMono-Regular", "monospace"],
      },
      spacing: {
        '18': '4.5rem',
        '88': '22rem',
        '128': '32rem',
      },
    },
  },
  plugins: [],
};
