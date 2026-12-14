(import spork/test)

(def button-grammar
  (let [tag-button (fn [tag] (fn [args] {:action tag :args args}))]
    {:replace
     ~(cmt (group (* (<- (some :d)) "->" (<- (some :d))))
           ,(tag-button :replace))
     :append
     ~(cmt (group (<- (some :d)))
           ,(tag-button :append))
     :multiply
     ~(cmt (group (* "*" (<- (some :d))))
           ,(tag-button :multiply))
     :divide
     ~(cmt (group (* "/" (<- (some :d))))
           ,(tag-button :divide))
     :oct
     ~(cmt (group "oct")
           ,(tag-button :oct))
     :bksp
     ~(cmt (group "bksp")
           ,(tag-button :bksp))
     :button
     '(* "[" (+ :replace :append :multiply :divide :oct :bksp) "]")
     :main
     '(* (some (* (any " ") :button)) -1)}))

(defn reify
  [{:action action
    :args args}]
  (cond
    (= action :bksp)
    (fn [value]
      (let [str (string/format "%d" value)
            truncated (string/slice str 0 (- (length str) 1))]
        (if (empty? truncated)
          (int/u64 0)
          (int/u64 truncated))))

    (= action :replace)
    (fn [value]
      (let [@[patt subst] args]
        (->> value
             (string/format "%d")
             (string/replace-all patt subst)
             (int/u64))))

    (= action :append)
    (fn [value]
      (->> value
           (string/format "%d")
           (array/insert @[(first args)] 0)
           (string/join)
           (int/u64)))

    (= action :oct)
    (fn [value]
      (->> value
           (string/format "%o")
           (int/u64)))

    (= action :multiply)
    (fn [value] (* value (int/u64 (first args))))

    (= action :divide)
    (fn [value] (/ value (int/u64 (first args))))))

(defn solve-part-one [input]
  (let [initial-state {:value (int/u64 0) :pressed 0}
        max-presses 3
        instructions (peg/match button-grammar input)]

    (var seen @{(int/u64 0) true})
    (var search @[initial-state])

    (while (not (empty? search))
      (let [{:value value :pressed pressed} (array/pop search)]
        (each operation instructions
          (let [final-button? (<= max-presses (+ 1 pressed))
                result ((reify operation) value)
                new-value? (nil? (get seen result))]
            (when new-value?
              (set (seen result) true)
              (when (not final-button?)
                (array/push search {:value result
                                    :pressed (+ 1 pressed)})))))))

    (sum (keys seen))))

(defn solve-part-two [input]
  (let [initial-state (int/u64 0)
        instructions (peg/match button-grammar input)]

    (var seen @{(int/u64 0) true})
    (var search @[initial-state])

    (while (not (empty? search))
      (let [value (array/pop search)]
        (each operation instructions
          (let [result ((reify operation) value)
                new-value? (nil? (get seen result))
                overflowing? (> result (int/u64 9999))
                continue? (and new-value? (not overflowing?))]
            (when continue?
              (set (seen result) true)
              (array/push search result))))))

    (sum (keys seen))))

(defn tests []
  (test/start-suite 0)
  (let [example "[9] [*9] [/2] [1->9] [oct] [bksp]"
        expected @[{:action :append :args @["9"]}
                   {:action :multiply :args @["9"]}
                   {:action :divide :args @["2"]}
                   {:action :replace :args @["1" "9"]}
                   {:action :oct :args @[]}
                   {:action :bksp :args @[]}]
        parsed (peg/match button-grammar example)]
    (test/assert
      (deep= parsed expected)))

  (let [tests [{:instr "[9]" :microwave 1 :expected 19}
               {:instr "[*9]" :microwave 1 :expected 9}
               {:instr "[/2]" :microwave 24 :expected 12}
               {:instr "[oct]" :microwave 16 :expected 20}
               {:instr "[1->9]" :microwave 16 :expected 96}
               {:instr "[bksp]" :microwave 16 :expected 1}]]
    (each {:instr instr
           :microwave microwave
           :expected expected} tests
      (let [button (first (peg/match button-grammar instr))]
        (= ((reify button) microwave) (int/u64 expected)))))

  (let [example "[9] [*9] [/2] [1->9] [oct] [bksp]"
        part-one-expected (int/u64 4268)
        part-one-solution (solve-part-one example)
        part-two-expected (int/u64 35332647)
        part-two-solution (solve-part-two example)]
    (test/assert
      (= part-one-expected part-one-solution)
      (string/format "expected %v, got %v" part-one-expected part-one-solution))
    (test/assert
      (= part-two-expected part-two-solution)
      (string/format "expected %v, got %v" part-two-expected part-two-solution)))

  (test/end-suite))


(defn main [args]
  (tests)
  (def input "[0->9] [oct] [1->9] [*6] [7] [bksp] [5] [*9] [/2]")
  (def answers
    @{:part-one (solve-part-one input)
      :part-two (solve-part-two input)})
  (print (string/format "part one: %d" (get answers :part-one)))
  (print (string/format "part two: %d" (get answers :part-two))))
