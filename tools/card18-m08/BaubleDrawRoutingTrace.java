package magicai;

import com.google.gson.Gson;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;

import static java.util.Objects.requireNonNull;

/** Shared scenario input and trace windows. Each adapter drives its own native game. */
public final class BaubleDrawRoutingTrace {
    public static final Gson JSON = new Gson();
    public static final String BAUBLE = "Mishra's Bauble";
    public static final String BOWMASTERS = "Orcish Bowmasters";
    public static final String FAMILIAR = "Obstinate Familiar";
    public static final String THIEF = "Notion Thief";

    public final JsonObject setup;
    public final List<JsonObject> objects = new ArrayList<>();
    public final int baubles;
    public final boolean throughTurnThree;
    public final boolean expectUpkeepDrawLoss;
    public final JsonObject points = new JsonObject();
    public final JsonObject diagnostics = new JsonObject();
    private final String scenario;
    private final JsonObject branch;
    private final JsonArray looks = new JsonArray();
    private final JsonArray replacements = new JsonArray();
    private final JsonArray targets = new JsonArray();
    private final JsonArray questions = new JsonArray();
    private JsonObject ordering;

    public static JsonObject fixture() throws Exception {
        Path input = Paths.get(System.getProperty("magicai.bauble.input"));
        return JsonParser.parseString(new String(Files.readAllBytes(input), StandardCharsets.UTF_8))
                .getAsJsonObject();
    }

    public BaubleDrawRoutingTrace(JsonObject fixture, String scenario) {
        this.scenario = scenario;
        setup = fixture.getAsJsonObject("setup");
        branch = fixture.getAsJsonObject("cases").getAsJsonObject(scenario);
        if (!"One".equals(setup.get("active").getAsString())) throw new AssertionError(setup);
        boolean empty = flag("empty_activator");
        for (JsonElement value : setup.getAsJsonArray("objects")) {
            JsonObject row = value.getAsJsonObject();
            if (empty && "One".equals(row.get("owner").getAsString())
                    && "Library".equals(row.get("zone").getAsString())) continue;
            objects.add(row);
        }
        if (branch.has("objects")) {
            for (JsonElement value : branch.getAsJsonArray("objects")) objects.add(value.getAsJsonObject());
        }
        baubles = (int) objects.stream().filter(row -> BAUBLE.equals(row.get("card").getAsString())).count();
        throughTurnThree = flag("through_turn_three");
        expectUpkeepDrawLoss = flag("expect_upkeep_draw_loss");
    }

    private boolean flag(String key) {
        return branch.has(key) && branch.get(key).getAsBoolean();
    }

    private void point(String key, JsonObject value) {
        if (!points.has(key)) points.add(key, value);
    }

    public void priority(JsonObject state, int announced) {
        int turn = state.get("turn").getAsInt();
        String step = state.get("step").getAsString();
        JsonArray stack = state.getAsJsonArray("stack");
        if (turn == 1 && "PrecombatMain".equals(step)) {
            String key = announced == 0 ? "initial"
                    : (stack.size() == 0 ? "look_finished_" : "activation_") + announced;
            point(key, state);
        } else if (turn == 2 && "Upkeep".equals(step)) {
            int pending = 0;
            for (JsonElement value : stack) {
                if ("draw".equals(value.getAsJsonObject().get("kind").getAsString())) pending++;
            }
            int resolved = baubles - pending;
            if (resolved == 0) {
                point("upkeep_start", state);
            } else {
                String key = "after_draw_" + resolved;
                if (!points.has(key)) {
                    point(key, state);
                } else if (points.getAsJsonObject(key).getAsJsonArray("stack").size() == pending + 1
                        && stack.size() == pending) {
                    point("after_observer_" + resolved, state);
                }
            }
        } else if ("Draw".equals(step)) {
            if (turn == 2) point("draw_step", state);
            if (turn == 3) point("next_turn_draw", state);
        }
    }

    public String lastPoint() {
        if (expectUpkeepDrawLoss) return "terminal";
        return throughTurnThree ? "next_turn_draw" : "draw_step";
    }

    public void look(String actor, String owner, int source, String card) {
        JsonObject value = new JsonObject();
        value.addProperty("actor", actor);
        value.addProperty("owner", owner);
        value.addProperty("source", source);
        value.addProperty("card", card);
        looks.add(value);
    }

    public void orderedDraws(String actor, List<Integer> offered) {
        if (ordering != null) throw new AssertionError("duplicate upkeep ordering prompt");
        ordering = new JsonObject();
        ordering.addProperty("actor", actor);
        ordering.add("offered", JSON.toJsonTree(offered));
        ordering.add("bottom_to_top", JSON.toJsonTree(new int[]{1, 2}));
    }

    private JsonObject replacement(String kind, int turn, String step, String actor) {
        JsonObject value = new JsonObject();
        value.addProperty("kind", kind);
        value.addProperty("turn", turn);
        value.addProperty("step", step);
        value.addProperty("actor", actor);
        replacements.add(value);
        return value;
    }

    public int orderReplacement(int turn, String step, String actor, List<String> offered) {
        String selected = requireNonNull(branch.get("first_replacement"), "unexpected replacement choice")
                .getAsString();
        int index = offered.indexOf(selected);
        if (index < 0) throw new AssertionError(offered);
        JsonObject value = replacement("order", turn, step, actor);
        value.add("offered", JSON.toJsonTree(offered));
        value.addProperty("selected", selected);
        return index;
    }

    public boolean confirmSkip(int turn, String step, String actor, String question) {
        boolean accept = "Upkeep".equals(step) && flag("accept_skip_in_upkeep");
        JsonObject value = replacement("confirm", turn, step, actor);
        value.addProperty("source", FAMILIAR);
        value.addProperty("accept", accept);
        questions.add(question);
        return accept;
    }

    public void target(String actor, List<String> offered, String selected) {
        JsonObject value = new JsonObject();
        value.addProperty("actor", actor);
        value.addProperty("source", BOWMASTERS);
        value.add("offered_players", JSON.toJsonTree(offered));
        value.addProperty("target", selected);
        targets.add(value);
    }

    public void write(String caster) throws Exception {
        diagnostics.add("optional_questions", questions);
        JsonObject trace = new JsonObject();
        trace.addProperty("caster", caster);
        trace.add("points", points);
        trace.add("looks", looks);
        trace.add("replacements", replacements);
        trace.add("targets", targets);
        trace.add("ordering", ordering);
        trace.add("diagnostics", diagnostics);
        Path output = Paths.get(System.getProperty("magicai.bauble.output"), scenario + "-" + caster + ".json");
        Files.write(output, (trace + "\n").getBytes(StandardCharsets.UTF_8));
    }
}
