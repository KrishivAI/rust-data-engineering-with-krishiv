// Day 29: the dashboard side of the mini lakehouse.
// Asks a running `krishiv server` for the numbers in the gold Delta table, over the network.
// Remote mode needs no engine binary here: the engine runs in the server.
//
//   node dashboard.mjs            (server at krishiv://127.0.0.1:15002)
//   KRISHIV_REMOTE=krishiv://host:15002 KRISHIV_TOKEN=... node dashboard.mjs
import { resolve } from "node:path";
import { Session } from "@krishivai/krishiv";

const gold = process.env.GOLD_TABLE ?? resolve(import.meta.dirname, "../data/gold/daily_sales");

// The same question report/src/main.rs asks, word for word.
const DASHBOARD_SQL = `
    SELECT region,
           SUM(orders)  AS orders,
           SUM(revenue) AS revenue
    FROM delta.\`${gold}\`
    GROUP BY region
    ORDER BY revenue DESC`;

const url = process.env.KRISHIV_REMOTE ?? "krishiv://127.0.0.1:15002";
let builder = Session.builder().remote(url);
if (process.env.KRISHIV_TOKEN) builder = builder.token(process.env.KRISHIV_TOKEN);
const spark = await builder.getOrCreate();
try {
  // bigint and decimal values arrive as strings by default, so nothing is rounded.
  const rows = await spark.sql(DASHBOARD_SQL).collect({ bigint: "string" });
  console.table(rows);
  const total = rows.reduce((sum, r) => sum + Number(r.revenue), 0);
  console.log(`regions: ${rows.length}, revenue: ${total.toFixed(2)}`);
} catch (e) {
  // Every failure is a KrishivError; query errors carry a Spark error class.
  const cls = e.errorClass ? ` [${e.errorClass}]` : "";
  console.error(`dashboard failed${cls}: ${e.message.split(". ")[0]}`);
  if (!e.errorClass) console.error(`is krishiv server running at ${url}?`);
  process.exitCode = 1;
} finally {
  await spark.close();
}
