import "./runtime";
import { titles } from "./scenarios/titles";

process.stdout.write(JSON.stringify(titles()));
