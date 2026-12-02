import { Hono } from "hono";
import { auth } from "./auth";

export const authRoutes = new Hono().on(["GET", "POST"], "/*", (c) => auth.handler(c.req.raw));
