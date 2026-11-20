package magicai.cantrip;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Random;
import java.util.Set;

/** Shared fixture choices and trace shape. The adapters supply native observations. */
public final class FetchInterferenceFixture {
    private static final Gson JSON = new GsonBuilder().serializeNulls().setPrettyPrinting().create();

    public final String name;
    public final String spell;
    public final String manaSource;
    public final String fetch;
    public final List<String> hand;
    public final List<String> library;
    public final String opponentHand;
    public final String opponentLibrary;
    public final boolean fetchInResponse;
    public final String selectLand;
    public final int[] fetchTape;
    public final List<String> putBack;
    public final List<String> order;
    public final boolean ponderShuffle;
    public final int[] ponderTape;

    private final JsonArray events = new JsonArray();
    private final Set<String> boundaries = new HashSet<>();

    private FetchInterferenceFixture(JsonObject input, JsonObject scenario) {
        name = string(scenario, "name");
        spell = string(scenario, "spell");
        manaSource = string(input, "mana_source");
        fetch = string(input, "fetch");
        hand = strings(input, "hand");
        library = strings(input, "library");
        opponentHand = string(input, "opponent_hand");
        opponentLibrary = string(input, "opponent_library");
        fetchInResponse = scenario.get("fetch_in_response").getAsBoolean();
        selectLand = scenario.get("select_land").isJsonNull() ? null : string(scenario, "select_land");
        fetchTape = JSON.fromJson(scenario.get("fetch_tape"), int[].class);
        putBack = strings(scenario, "put_back");
        order = strings(scenario, "order");
        ponderShuffle = scenario.has("ponder_shuffle") && scenario.get("ponder_shuffle").getAsBoolean();
        ponderTape = scenario.has("ponder_tape") ? JSON.fromJson(scenario.get("ponder_tape"), int[].class) : new int[0];
    }

    public static List<FetchInterferenceFixture> read() throws IOException {
        JsonObject input = JsonParser.parseString(new String(Files.readAllBytes(
                Paths.get(System.getProperty("magicai.fetchInterference.input"))), StandardCharsets.UTF_8))
                .getAsJsonObject();
        List<FetchInterferenceFixture> cases = new ArrayList<>();
        input.getAsJsonArray("cases").forEach(row -> cases.add(new FetchInterferenceFixture(input, row.getAsJsonObject())));
        return cases;
    }

    private static String string(JsonObject object, String key) {
        return object.get(key).getAsString();
    }

    private static List<String> strings(JsonObject object, String key) {
        return object.has(key) ? Arrays.asList(JSON.fromJson(object.get(key), String[].class)) : Collections.emptyList();
    }

    public static List<String> reversed(List<String> cards) {
        List<String> copy = new ArrayList<>(cards);
        Collections.reverse(copy);
        return copy;
    }

    public static JsonObject state(int life, int opponentLife, List<String> hand, List<String> library,
            List<String> battlefield, List<String> graveyard) {
        JsonObject state = new JsonObject();
        state.add("life", JSON.toJsonTree(Arrays.asList(life, opponentLife)));
        state.add("hand", JSON.toJsonTree(hand));
        state.add("library", JSON.toJsonTree(library));
        state.add("battlefield", JSON.toJsonTree(battlefield));
        state.add("graveyard", JSON.toJsonTree(graveyard));
        return state;
    }

    public boolean has(String name) {
        return boundaries.contains(name);
    }

    private JsonObject event(String name) {
        if (!boundaries.add(name)) throw new AssertionError(this.name + ": duplicate " + name);
        JsonObject event = new JsonObject();
        event.addProperty("name", name);
        events.add(event);
        return event;
    }

    public void point(String name, JsonObject state, List<String> stack) {
        JsonObject event = event(name);
        event.add("state", state);
        event.add("stack", JSON.toJsonTree(stack));
    }

    public JsonObject window(String name, JsonObject state, List<String> cards) {
        JsonObject event = event(name);
        event.add("state", state);
        event.addProperty("actor", "caster");
        event.add("cards", JSON.toJsonTree(cards));
        return event;
    }

    public void search(JsonObject state, List<String> cards, String selected) {
        window("search", state, cards).addProperty("selected", selected);
    }

    public void shuffleChoice(JsonObject state, boolean answer) {
        JsonObject event = event("ponder_shuffle_choice");
        event.add("state", state);
        event.addProperty("actor", "caster");
        event.addProperty("accept", answer);
    }

    public void shuffled(String name, List<String> before, List<String> after, int[] tape) {
        JsonObject event = event(name);
        event.add("before", JSON.toJsonTree(before));
        event.add("after", JSON.toJsonTree(after));
        event.add("draws", JSON.toJsonTree(tape));
    }

    public void write() throws IOException {
        JsonObject trace = new JsonObject();
        trace.addProperty("scenario", name);
        trace.add("events", events);
        Files.write(Paths.get(System.getProperty("magicai.fetchInterference.output"), name + ".json"),
                (JSON.toJson(trace) + "\n").getBytes(StandardCharsets.UTF_8));
    }

    /** Find a seeded Java stream starting with the fixture's bounded swap indices. */
    public long shuffleSeed(int size, int[] tape) {
        if (tape.length != size - 1) throw new AssertionError(name + ": wrong tape length for library size " + size);
        for (long seed = 0; seed < 100_000; seed++) {
            Random random = new Random(seed);
            int i = 0;
            while (i < tape.length && random.nextInt(size - i) == tape[i]) i++;
            if (i == tape.length) return seed;
        }
        throw new AssertionError(name + ": no Java seed found for the requested bounded outcomes");
    }

    @Override public String toString() {
        return name;
    }
}
