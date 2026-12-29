import java.lang.reflect.*; import java.util.*; import java.util.stream.*;
// Prints Rec.java: PlayerControllerAi with every choice method logged. Outermost calls only, so the AI's own thinking stays out.
public class Gen {
  static final Set<String> SKIP = Set.of("chooseSpellAbilityToPlay","playChosenSpellAbility","declareAttackers","declareBlockers","cheatShuffle","reveal","notifyOfValue","autoPassCancel","awaitNextInput","cancelAwaitNextInput","isAI","getFullControl","getAnteResult","complainCardsCantPlayWell","resetAtEndOfTurn","isOrderedZone","isGuiPlayer","tempShowCards","endTempShowCards","sideboardsByItself","getSideboardingReport","canPlayUnlimitedLands","revealAnte","revealAISkipCards","revealUnsupported","getCostDecisionMaker","sideboard","getGame","getMatch","getPlayer","getLobbyPlayer");
  public static void main(String[] a) throws Exception {
    Class<?> C = Class.forName("forge.game.player.PlayerController"), S = Class.forName("forge.ai.PlayerControllerAi"); StringBuilder b = new StringBuilder("@SuppressWarnings({\"unchecked\",\"rawtypes\"}) public class Rec extends RecBase {\n public Rec(forge.game.Game g, forge.game.player.Player p, forge.LobbyPlayer l){super(g,p,l);}\n");
    for (Method m : C.getMethods()) {
      int k = m.getModifiers(); if (m.getDeclaringClass() != C || Modifier.isFinal(k) || Modifier.isStatic(k) || SKIP.contains(m.getName())) continue;
      Method o = Arrays.stream(S.getMethods()).filter(x -> x.getName().equals(m.getName()) && Arrays.equals(x.getParameterTypes(), m.getParameterTypes()) && !x.isBridge()).findFirst().get(); if (Modifier.isFinal(o.getModifiers())) continue; String R = o.getReturnType().getCanonicalName();
      Class<?>[] t = m.getParameterTypes(); String ps = IntStream.range(0, t.length).mapToObj(i -> t[i].getCanonicalName() + " a" + i).collect(Collectors.joining(",")), as = IntStream.range(0, t.length).mapToObj(i -> "a" + i).collect(Collectors.joining(",")); boolean v = m.getReturnType() == void.class;
      b.append(" @Override public ").append(R).append(' ').append(m.getName()).append('(').append(ps).append("){depth++; ").append(v ? "" : R + " r; ").append("try{").append(v ? "" : "r=").append("super.").append(m.getName()).append('(').append(as).append(");}finally{depth--;} log(\"").append(m.getName()).append("\",").append(v ? "null" : "r").append(as.isEmpty() ? "" : "," + as).append(");").append(v ? "" : " return r;").append("}\n");
    }
    System.out.println(b.append("}"));
  }
}
