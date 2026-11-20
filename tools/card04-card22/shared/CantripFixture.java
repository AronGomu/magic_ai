package magicai.cantrip;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Random;

/** Shared input and trace format. Each test adapter supplies native observations. */
public final class CantripFixture {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();

    public final String name;
    public final String spell;
    public final String replacementSource;
    public final String opponentHand;
    public final String opponentLibrary;
    public final List<String> hand;
    public final List<String> library;
    public final List<String> putBack;
    public final List<String> order;
    public final boolean shuffle;
    public final int[] tape;
    public final boolean[] replacementAnswers;
    public final boolean loses;

    public final JsonObject trace = new JsonObject();
    private final JsonArray callbacks = new JsonArray();
    private final JsonArray replacements = new JsonArray();

    private CantripFixture(JsonObject input, JsonObject scenario) {
        name = scenario.get("name").getAsString();
        spell = scenario.get("spell").getAsString();
        replacementSource = input.get("replacement_source").getAsString();
        opponentHand = input.get("opponent_hand").getAsString();
        opponentLibrary = input.get("opponent_library").getAsString();
        hand = strings(scenario, "hand");
        library = strings(scenario, "library");
        putBack = strings(scenario, "put_back");
        order = strings(scenario, "order");
        shuffle = scenario.has("shuffle") && scenario.get("shuffle").getAsBoolean();
        tape = scenario.has("tape") ? JSON.fromJson(scenario.get("tape"), int[].class) : new int[0];
        replacementAnswers = scenario.has("replacement_answers")
                ? JSON.fromJson(scenario.get("replacement_answers"), boolean[].class) : new boolean[0];
        loses = scenario.getAsJsonObject("finish").get("loses").getAsBoolean();
        trace.addProperty("scenario", name);
        trace.add("draw_replacements", replacements);
        trace.add("callbacks", callbacks);
    }

    private static List<String> strings(JsonObject object, String key) {
        return object.has(key) ? Arrays.asList(JSON.fromJson(object.get(key), String[].class))
                : Collections.emptyList();
    }

    public static List<CantripFixture> read() throws IOException {
        Path fixture = Paths.get(System.getProperty("magicai.cantrip.input"));
        JsonObject input = JsonParser.parseString(new String(Files.readAllBytes(fixture), StandardCharsets.UTF_8))
                .getAsJsonObject();
        List<CantripFixture> cases = new ArrayList<>();
        input.getAsJsonArray("cases").forEach(item -> cases.add(new CantripFixture(input, item.getAsJsonObject())));
        return cases;
    }

    public static List<String> reversed(List<String> cards) {
        List<String> reverse = new ArrayList<>(cards);
        Collections.reverse(reverse);
        return reverse;
    }

    public static JsonObject zones(List<String> hand, List<String> library, List<String> graveyard,
                                   List<String> exile) {
        JsonObject zones = new JsonObject();
        zones.add("hand", JSON.toJsonTree(hand));
        zones.add("library", JSON.toJsonTree(library));
        zones.add("graveyard", JSON.toJsonTree(graveyard));
        zones.add("exile", JSON.toJsonTree(exile));
        return zones;
    }

    private static JsonObject point(JsonObject zones) {
        JsonObject point = new JsonObject();
        point.addProperty("actor", "One");
        point.add("zones", zones);
        return point;
    }

    public void window(String key, JsonObject zones, List<String> cards) {
        JsonObject point = point(zones);
        point.add("cards", JSON.toJsonTree(cards));
        observe(key, point);
    }

    public void shuffleChoice(JsonObject zones, boolean answer) {
        JsonObject point = point(zones);
        point.addProperty("accept", answer);
        observe("shuffle", point);
    }

    public void shuffled(List<String> orderedCards) {
        JsonObject point = new JsonObject();
        point.add("library", JSON.toJsonTree(orderedCards));
        observe("shuffled", point);
    }

    public boolean nextReplacement(JsonObject zones, String source) {
        if (!source.equals(replacementSource) || replacements.size() >= replacementAnswers.length) {
            throw new AssertionError(name + ": unexpected replacement by " + source);
        }
        boolean accept = replacementAnswers[replacements.size()];
        JsonObject point = point(zones);
        point.addProperty("source", source);
        point.addProperty("accept", accept);
        replacements.add(point);
        return accept;
    }

    public void callback(String kind, List<String> offered, String selected) {
        JsonObject call = new JsonObject();
        call.addProperty("kind", kind);
        call.add("offered", JSON.toJsonTree(offered));
        call.addProperty("selected", selected);
        callbacks.add(call);
    }

    public void observe(String key, JsonObject point) {
        if (trace.has(key)) throw new AssertionError(name + ": duplicate " + key);
        trace.add(key, point);
    }

    public void finish(JsonObject zones, String outcome) throws IOException {
        JsonObject point = new JsonObject();
        point.add("zones", zones);
        point.addProperty("outcome", outcome);
        observe("final", point);
        Path out = Paths.get(System.getProperty("magicai.cantrip.output"), name + ".json");
        Files.write(out, (JSON.toJson(trace) + "\n").getBytes(StandardCharsets.UTF_8));
        if (!(loses ? "Winner:Two" : "Active").equals(outcome) || trace.has("before_loss") != loses
                || trace.has("shuffled") != shuffle || replacements.size() != replacementAnswers.length) {
            throw new AssertionError(name + ": unexpected outcome or callback count: " + JSON.toJson(trace));
        }
    }

    /** Find a Java RNG seed for the fixture's bounded Fisher–Yates swap indices. */
    public long shuffleSeed(int librarySize) {
        if (!shuffle || tape.length != Math.max(0, librarySize - 1)) {
            throw new AssertionError(name + ": wrong shuffle tape length");
        }
        for (long seed = 0; seed < 100_000; seed++) {
            Random random = new Random(seed);
            int i = 0;
            while (i < tape.length && random.nextInt(librarySize - i) == tape[i]) i++;
            if (i == tape.length) return seed;
        }
        throw new AssertionError(name + ": no Java seed found for the requested bounded outcomes");
    }

    @Override
    public String toString() {
        return name;
    }
}
