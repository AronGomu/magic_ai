package forge.ai.simulation;

import com.google.gson.*;
import java.lang.management.ManagementFactory;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import org.testng.annotations.Test;

/** Project-owned warm adapter baseline. Timed batches include native test setup,
 * scripted rules, assertions, projection encoding and filesystem writes. They
 * exclude JVM startup, Maven, and the post-batch equality audit; they are not
 * isolated engine timings or cross-engine speedup measurements.
 */
public class MagicAiWarmBenchmarkTest {
    @Test
    public void benchmark() throws Exception {
        Path planPath = Paths.get(System.getProperty("magicai.benchmark.plan"));
        JsonObject plan = JsonParser.parseString(read(planPath)).getAsJsonObject();
        int warmup = plan.get("warmup").getAsInt(), samples = plan.get("samples").getAsInt();
        if (warmup < 1 || samples < 1 || warmup > 10000 || samples > 10000) {
            throw new IllegalArgumentException("positive bounded warmup/sample counts required");
        }
        JsonArray rows = new JsonArray();
        for (JsonElement element : plan.getAsJsonArray("families")) {
            JsonObject family = element.getAsJsonObject();
            Path scenarios = Paths.get(family.get("scenarios").getAsString());
            Path expected = Paths.get(family.get("expected").getAsString());
            Path output = Paths.get(family.get("output").getAsString());
            Files.createDirectories(output);
            List<Path> inputs = new ArrayList<>();
            try (java.util.stream.Stream<Path> paths = Files.list(scenarios)) {
                paths.filter(p -> p.toString().endsWith(".json")).sorted().forEach(inputs::add);
            }
            if (inputs.isEmpty()) throw new IllegalArgumentException("empty benchmark workload");
            Map<String, JsonElement> reference = new TreeMap<>();
            for (Path input : inputs) {
                reference.put(input.getFileName().toString(),
                    JsonParser.parseString(read(expected.resolve(input.getFileName()))));
            }
            System.setProperty("magicai.scenarios", scenarios.toString());
            System.setProperty("magicai.output", output.toString());
            Class<?> adapter = Class.forName(family.get("adapter_class").getAsString());
            JsonArray measurements = new JsonArray();
            for (int iteration = 0; iteration < warmup + samples; iteration++) {
                for (Path input : inputs) Files.deleteIfExists(output.resolve(input.getFileName()));
                long collectionsBefore = gcCount(), gcMillisBefore = gcMillis();
                long start = System.nanoTime();
                runAdapter(adapter, inputs.size());
                long elapsed = System.nanoTime() - start;
                long collections = gcCount() - collectionsBefore, collectionMillis = gcMillis() - gcMillisBefore;
                long heapUsed = ManagementFactory.getMemoryMXBean().getHeapMemoryUsage().getUsed();
                // Require every fresh output to equal the pinned, receipt-verified
                // reference projection, including known cross-engine discrepancies.
                for (Map.Entry<String, JsonElement> item : reference.entrySet()) {
                    JsonElement actual = JsonParser.parseString(read(output.resolve(item.getKey())));
                    if (!actual.equals(item.getValue())) throw new AssertionError("projection changed: " + item.getKey());
                }
                if (iteration >= warmup) {
                    JsonObject measurement = new JsonObject();
                    measurement.addProperty("adapter_batch_ns", elapsed);
                    measurement.addProperty("scenario_count", inputs.size());
                    measurement.addProperty("gc_collections", collections);
                    measurement.addProperty("gc_millis", collectionMillis);
                    measurement.addProperty("heap_used_after_bytes", heapUsed);
                    measurements.add(measurement);
                }
            }
            JsonObject row = new JsonObject();
            row.addProperty("family", family.get("family").getAsString());
            row.addProperty("scenarios", inputs.size());
            row.add("samples", measurements);
            rows.add(row);
        }
        JsonObject report = new JsonObject();
        report.addProperty("schema", 1);
        report.addProperty("engine", "forge");
        report.addProperty("warmup", warmup);
        report.addProperty("samples_per_family", samples);
        report.addProperty("java_version", System.getProperty("java.version"));
        report.addProperty("vm_name", System.getProperty("java.vm.name"));
        report.add("vm_arguments", new Gson().toJsonTree(ManagementFactory.getRuntimeMXBean().getInputArguments()));
        report.addProperty("max_heap_bytes", Runtime.getRuntime().maxMemory());
        report.add("rows", rows);
        Path reportPath = Paths.get(plan.get("report").getAsString());
        Files.write(reportPath, new GsonBuilder().setPrettyPrinting().create().toJson(report).getBytes(StandardCharsets.UTF_8), StandardOpenOption.CREATE_NEW);
    }

    private static String read(Path path) throws Exception {
        return new String(Files.readAllBytes(path), StandardCharsets.UTF_8);
    }

    private static long gcCount() {
        return ManagementFactory.getGarbageCollectorMXBeans().stream().mapToLong(b -> Math.max(0, b.getCollectionCount())).sum();
    }

    private static long gcMillis() {
        return ManagementFactory.getGarbageCollectorMXBeans().stream().mapToLong(b -> Math.max(0, b.getCollectionTime())).sum();
    }

    private static void runAdapter(Class<?> adapter, int expected) {
        org.testng.TestNG runner = new org.testng.TestNG();
        runner.setUseDefaultListeners(false);
        runner.setVerbose(0);
        runner.setTestClasses(new Class<?>[]{adapter});
        org.testng.TestListenerAdapter listener = new org.testng.TestListenerAdapter();
        runner.addListener(listener);
        runner.run();
        if (runner.hasFailure() || listener.getPassedTests().size() != expected
                || !listener.getSkippedTests().isEmpty() || !listener.getFailedTests().isEmpty()
                || !listener.getConfigurationFailures().isEmpty()) {
            throw new AssertionError("incomplete reference execution: " + listener.getFailedTests());
        }
    }
}

