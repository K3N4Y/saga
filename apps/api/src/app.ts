import { Hono } from "hono";
import { cors } from "hono/cors";
import { authRoutes } from "./modules/auth/auth.routes";

export const app = new Hono()
  .use(
    "/api/*",
    cors({
      origin: "http://localhost:3001",
      allowHeaders: ["Content-Type", "Authorization"],
      allowMethods: ["GET", "POST", "OPTIONS"],
      credentials: true,
    }),
  )
  .route("/api/auth", authRoutes);
