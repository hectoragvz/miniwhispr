import React from "react";
import ReactDOM from "react-dom/client";
import "../window.css";
import { SetupWindow } from "./SetupWindow";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <SetupWindow />
  </React.StrictMode>,
);
