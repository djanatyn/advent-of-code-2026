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
             (string/replace patt subst)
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
    (print (string/format "%j" parsed))
    (test/assert
      (deep= parsed expected)))

  (let [instruction "[9]"
        microwave 1
        [button] (peg/match button-grammar instruction)]
    (test/assert (= ((reify button) microwave) (int/u64 19))))

  (let [instruction "[*9]"
        microwave 1
        [button] (peg/match button-grammar instruction)]
    (test/assert (= ((reify button) microwave) (int/u64 9))))

  (let [instruction "[/2]"
        microwave 24
        [button] (peg/match button-grammar instruction)]
    (test/assert (= ((reify button) microwave) (int/u64 12))))

  (let [instruction "[1->9]"
        microwave 19
        [button] (peg/match button-grammar instruction)]
    (test/assert (= ((reify button) microwave) (int/u64 99))))

  (let [instruction "[oct]"
        microwave 16
        [button] (peg/match button-grammar instruction)]
    (test/assert (= ((reify button) microwave) (int/u64 20))))

  (let [instruction "[bksp]"
        microwave 16
        [button] (peg/match button-grammar instruction)]
    (test/assert (= ((reify button) microwave) (int/u64 1))))

  (test/end-suite))

(defn main [args]
  (tests))
