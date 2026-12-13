(import spork/test)

# [A]    => append
# [*A]   => multiply
# [/A]   => divide
# [A->B] => replace
# [oct]  => octal
# [bksp] => bksp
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

(def example "[9] [*9] [/2] [1->9] [oct] [bksp]")

(defn tests []
  (test/start-suite 0)
  (let [expected @[
         {:action :append :args @["9"]}
         {:action :multiply :args @["9"]}
         {:action :divide :args @["2"]}
         {:action :replace :args @["1" "9"]}
         {:action :oct :args @[]}
         {:action :bksp :args @[]}]
        parsed (peg/match button-grammar example)]
    (print (string/format "%j" parsed))
    (test/assert
      (deep= parsed expected)))
  (test/end-suite))

(defn main [args]
  (tests))
