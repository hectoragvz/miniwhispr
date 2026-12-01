import React from "react";
import ReactDOM from "react-dom/client";
import "../window.css";
import { KeyWindow } from "./KeyWindow";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <KeyWindow />
  </React.StrictMode>,
);
