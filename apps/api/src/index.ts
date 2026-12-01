import { greet } from "@saga/shared";

const server = Bun.serve({
  port: Number(process.env.PORT ?? 3000),
  fetch: () => new Response(greet("saga")),
});

console.log(`api en ${server.url}`);
